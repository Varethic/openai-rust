use crate::{BinaryStream, Client, Error, RawResponse, RequestOptions};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EmbeddingInput {
    Text(String),
    Texts(Vec<String>),
    Tokens(Vec<i64>),
    TokenBatches(Vec<Vec<i64>>),
}

impl From<&str> for EmbeddingInput {
    fn from(text: &str) -> Self {
        Self::Text(text.into())
    }
}

impl From<String> for EmbeddingInput {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EmbeddingEncoding {
    Float,
    Base64,
}

/// The explicit post-parser input distinguishes default decoding from any
/// explicit format choice, even an explicit null supplied by a compatibility caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmbeddingDecodeMode {
    Default,
    Explicit(Option<EmbeddingEncoding>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EmbeddingCreateRequest {
    pub input: EmbeddingInput,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<u64>,
    #[serde(rename = "encoding_format", skip_serializing_if = "Option::is_none")]
    pub encodingFormat: Option<EmbeddingEncoding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
}

impl EmbeddingCreateRequest {
    pub fn New(model: impl Into<String>, input: impl Into<EmbeddingInput>) -> Self {
        Self {
            input: input.into(),
            model: model.into(),
            dimensions: None,
            encodingFormat: None,
            user: None,
        }
    }

    fn Body(&self) -> Result<Value, Error> {
        if self.model.trim().is_empty() {
            return Err(Error::InvalidRequest("Model must not be empty".into()));
        }
        let mut body = serde_json::to_value(self)?;
        if self.encodingFormat.is_none() {
            let fields = body.as_object_mut().ok_or_else(|| {
                Error::InvalidRequest("Expected an embedding request object".into())
            })?;
            fields.insert("encoding_format".into(), Value::String("base64".into()));
        }
        Ok(body)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EmbeddingVector {
    Values(Vec<Number>),
    Base64(String),
}

impl EmbeddingVector {
    fn Decode(encoded: &str) -> Result<Vec<Number>, Error> {
        let bytes = STANDARD
            .decode(encoded.as_bytes())
            .map_err(|_| Error::InvalidResponse("Invalid embedding base64"))?;
        if !bytes.len().is_multiple_of(4) {
            return Err(Error::InvalidResponse(
                "Embedding buffer length is not divisible by four",
            ));
        }
        let values = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|chunk| {
                let value = f64::from(f32::from_le_bytes(*chunk));
                Number::from_f64(value).ok_or(Error::InvalidResponse(
                    "Embedding contains a non-finite value",
                ))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(values)
    }

    pub fn ToFloats(&self) -> Result<Vec<f64>, Error> {
        let decoded;
        let numbers = match self {
            Self::Values(values) => values,
            Self::Base64(encoded) => {
                decoded = Self::Decode(encoded)?;
                &decoded
            }
        };
        numbers
            .iter()
            .map(|value| {
                value.as_f64().ok_or(Error::InvalidResponse(
                    "Embedding contains an invalid numeric value",
                ))
            })
            .collect()
    }

    /// Source-compatible numeric projection: exactly representable integer
    /// inputs become f64 Numbers; integers that would lose precision remain
    /// integer Numbers. Raw/default native wire values are not changed.
    pub fn SourceCompatibleNumbers(&self) -> Result<Vec<Number>, Error> {
        let decoded;
        let values = match self {
            Self::Values(numbers) => numbers,
            Self::Base64(encoded) => {
                decoded = Self::Decode(encoded)?;
                &decoded
            }
        };
        Ok(values
            .iter()
            .map(|value| {
                let converted = if let Some(signed) = value.as_i64() {
                    let float = signed as f64;
                    if float as i128 == i128::from(signed) {
                        Number::from_f64(float)
                    } else {
                        None
                    }
                } else if let Some(unsigned) = value.as_u64() {
                    let float = unsigned as f64;
                    if float as u128 == u128::from(unsigned) {
                        Number::from_f64(float)
                    } else {
                        None
                    }
                } else {
                    None
                };
                converted.unwrap_or_else(|| value.clone())
            })
            .collect())
    }

    fn Normalize(&mut self) -> Result<(), Error> {
        if let Self::Base64(encoded) = self {
            *self = Self::Values(Self::Decode(encoded)?);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Embedding {
    pub embedding: EmbeddingVector,
    pub index: u64,
    pub object: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddingUsage {
    #[serde(rename = "prompt_tokens")]
    pub promptTokens: u64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EmbeddingResponse {
    pub data: Vec<Embedding>,
    pub model: String,
    pub object: String,
    pub usage: EmbeddingUsage,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl EmbeddingResponse {
    /// Decode only base64 vectors for the default request mode, in place.
    /// Explicit mode leaves all wire values untouched, including empty data.
    /// Other item/usage allocations and non-encoded vector values are retained.
    pub fn NormalizeInPlace(&mut self, mode: EmbeddingDecodeMode) -> Result<(), Error> {
        if matches!(mode, EmbeddingDecodeMode::Explicit(_)) {
            return Ok(());
        }
        if self.data.is_empty() {
            return Err(Error::InvalidResponse("No embedding data received"));
        }
        for item in &mut self.data {
            item.embedding.Normalize()?;
        }
        Ok(())
    }
}

#[derive(Deserialize)]
struct WireResponse {
    data: Option<Vec<Embedding>>,
    model: String,
    object: String,
    usage: EmbeddingUsage,
    #[serde(flatten)]
    additional: BTreeMap<String, Value>,
}

impl WireResponse {
    fn Parsed(self, explicitEncoding: bool) -> Result<EmbeddingResponse, Error> {
        let data = self
            .data
            .ok_or(Error::InvalidResponse("No embedding data received"))?;
        let mut response = EmbeddingResponse {
            data,
            model: self.model,
            object: self.object,
            usage: self.usage,
            additional: self.additional,
        };
        let mode = if explicitEncoding {
            EmbeddingDecodeMode::Explicit(None)
        } else {
            EmbeddingDecodeMode::Default
        };
        response.NormalizeInPlace(mode)?;
        Ok(response)
    }
}

/// Buffered exact wire bytes with the embedding endpoint-specific post-parser.
pub struct EmbeddingRawResponse {
    raw: RawResponse,
    explicitEncoding: bool,
}
impl EmbeddingRawResponse {
    pub fn Raw(&self) -> &RawResponse {
        &self.raw
    }
    pub fn Parse(&self) -> Result<EmbeddingResponse, Error> {
        self.raw
            .Parse::<WireResponse>()?
            .Parsed(self.explicitEncoding)
    }
}
/// Owned response body and endpoint-specific parse rule. The caller reads
/// the bounded stream; parsing these bytes never performs another request.
pub struct EmbeddingOpenResponse {
    stream: BinaryStream,
    explicitEncoding: bool,
}
impl EmbeddingOpenResponse {
    pub fn Stream(&mut self) -> &mut BinaryStream {
        &mut self.stream
    }
    pub fn ParseBody(&self, bytes: &[u8]) -> Result<EmbeddingResponse, Error> {
        serde_json::from_slice::<WireResponse>(bytes)?.Parsed(self.explicitEncoding)
    }
}

pub struct EmbeddingsResource<'a> {
    client: &'a Client,
}

impl Client {
    pub fn Embeddings(&self) -> EmbeddingsResource<'_> {
        EmbeddingsResource { client: self }
    }
}

impl EmbeddingsResource<'_> {
    pub async fn CreateRaw(&self, request: &EmbeddingCreateRequest) -> Result<RawResponse, Error> {
        let body = request.Body()?;
        self.client
            .RequestRaw(Method::POST, "embeddings", &[], Some(&body))
            .await
    }

    pub async fn CreateRawParsed(
        &self,
        request: &EmbeddingCreateRequest,
    ) -> Result<EmbeddingRawResponse, Error> {
        let raw = self.CreateRaw(request).await?;
        Ok(EmbeddingRawResponse {
            raw,
            explicitEncoding: request.encodingFormat.is_some(),
        })
    }
    pub async fn OpenCreate(
        &self,
        request: &EmbeddingCreateRequest,
        options: &RequestOptions,
    ) -> Result<EmbeddingOpenResponse, Error> {
        let body = request.Body()?;
        let stream = self
            .client
            .OpenRawWithOptions(Method::POST, "embeddings", &[], Some(&body), options)
            .await?;
        Ok(EmbeddingOpenResponse {
            stream,
            explicitEncoding: request.encodingFormat.is_some(),
        })
    }
    pub async fn Create(
        &self,
        request: &EmbeddingCreateRequest,
    ) -> Result<EmbeddingResponse, Error> {
        let body = request.Body()?;
        let explicitEncoding = request.encodingFormat.is_some();
        self.client
            .RequestTransform(
                Method::POST,
                "embeddings",
                &[],
                Some(&body),
                &RequestOptions::default(),
                |raw| {
                    EmbeddingRawResponse {
                        raw,
                        explicitEncoding,
                    }
                    .Parse()
                },
            )
            .await
    }
}

#[cfg(test)]
mod Tests {
    use super::*;
    use serde_json::json;

    fn Wire(data: Value) -> Result<WireResponse, serde_json::Error> {
        serde_json::from_value(json!({"data":data,"model":"fixture","object":"list",
            "usage":{"prompt_tokens":1,"total_tokens":1}}))
    }

    #[test]
    fn DefaultDecodesOnlyEncodedVectorsAndPreservesWireNumbers() -> Result<(), Error> {
        let encoded = STANDARD.encode([1.25f32.to_le_bytes(), (-2.5f32).to_le_bytes()].concat());
        let wire = Wire(json!([
            {"embedding":encoded,"index":0,"object":"embedding"},
            {"embedding":[0.5,1,9007199254740993u64],"index":1,"object":"embedding"},
            {"embedding":[],"index":2,"object":"embedding"}
        ]))?;
        let response = wire.Parsed(false)?;
        assert_eq!(response.data[0].embedding.ToFloats()?, vec![1.25, -2.5]);
        assert_eq!(
            serde_json::to_value(&response.data[1].embedding)?,
            json!([0.5, 1, 9007199254740993u64])
        );
        assert_eq!(response.data[2].embedding.ToFloats()?, Vec::<f64>::new());
        Ok(())
    }

    #[test]
    fn ExplicitFormatsPreserveMalformedStringsAndEmptyData() -> Result<(), Error> {
        let response =
            Wire(json!([{"embedding":"abc","index":0,"object":"embedding"}]))?.Parsed(true)?;
        assert_eq!(
            response.data[0].embedding,
            EmbeddingVector::Base64("abc".into())
        );
        assert!(response.data[0].embedding.ToFloats().is_err());
        assert!(Wire(json!([]))?.Parsed(true)?.data.is_empty());
        Ok(())
    }

    #[test]
    fn RejectsEmptyMissingAndInvalidDefaultEncoding() -> Result<(), Error> {
        assert!(Wire(json!([]))?.Parsed(false).is_err());
        assert!(Wire(Value::Null)?.Parsed(false).is_err());
        for encoded in [
            "abc".to_owned(),
            STANDARD.encode(b"abc"),
            STANDARD.encode(f32::INFINITY.to_le_bytes()),
        ] {
            assert!(
                Wire(json!([{"embedding":encoded,"index":0,"object":"embedding"}]))?
                    .Parsed(false)
                    .is_err()
            );
        }
        Ok(())
    }

    #[test]
    fn RequestDefaultEncodingAndExplicitFormat() -> Result<(), Error> {
        let mut request = EmbeddingCreateRequest::New("fixture", "text");
        assert_eq!(
            request.Body()?,
            json!({"model":"fixture","input":"text","encoding_format":"base64"})
        );
        request.encodingFormat = Some(EmbeddingEncoding::Float);
        request.dimensions = Some(3);
        assert_eq!(
            request.Body()?,
            json!({"model":"fixture","input":"text","encoding_format":"float","dimensions":3})
        );
        Ok(())
    }
}

#[cfg(test)]
mod SourceBehaviorTests {
    use super::*;
    use serde_json::json;
    fn Body(vectors: Vec<Value>) -> Value {
        json!({"data":vectors.into_iter().enumerate().map(|(index,embedding)|json!({"embedding":embedding,"index":index,"object":"embedding"})).collect::<Vec<_>>(),"model":"text-embedding-3-small","object":"list","usage":{"prompt_tokens":1,"total_tokens":1}})
    }
    fn Encoded() -> String {
        STANDARD.encode(
            [0.125f32, -2.5, 3.75]
                .into_iter()
                .flat_map(f32::to_le_bytes)
                .collect::<Vec<_>>(),
        )
    }
    #[test]
    fn PinnedMixedEmbeddingInPlaceRetainsResponseAndNonencodedAllocations() -> Result<(), Error> {
        for vectors in [
            vec![json!(Encoded()), json!([4.0, 5.0]), json!(Encoded())],
            vec![json!([1.0, 2.0]), json!([3.0, 4.0])],
        ] {
            let original = Body(vectors);
            let mut response: EmbeddingResponse = serde_json::from_value(original.clone())?;
            let data = response.data.as_ptr();
            let responseAddress = std::ptr::addr_of!(response);
            let usage = std::ptr::addr_of!(response.usage);
            let untouchedIndex = if response.data.len() == 3 { 1 } else { 0 };
            let unchanged = match &response.data[untouchedIndex].embedding {
                EmbeddingVector::Values(v) => v.as_ptr(),
                _ => return Err(Error::InvalidResponse("Expected numeric fixture")),
            };
            response.NormalizeInPlace(EmbeddingDecodeMode::Default)?;
            assert_eq!(std::ptr::addr_of!(response), responseAddress);
            assert_eq!(response.data.as_ptr(), data);
            assert_eq!(std::ptr::addr_of!(response.usage), usage);
            let after = match &response.data[untouchedIndex].embedding {
                EmbeddingVector::Values(v) => v.as_ptr(),
                _ => return Err(Error::InvalidResponse("Expected retained numeric fixture")),
            };
            assert_eq!(after, unchanged);
            assert_eq!(
                serde_json::to_value(&response.data[untouchedIndex].embedding)?,
                original["data"][untouchedIndex]["embedding"]
            );
            assert_eq!(response.model, "text-embedding-3-small");
            assert_eq!(serde_json::to_value(&response.usage)?, original["usage"]);
            if response.data.len() == 3 {
                assert_eq!(
                    response.data[0].embedding.ToFloats()?,
                    vec![0.125, -2.5, 3.75]
                );
                assert_eq!(
                    response.data[2].embedding.ToFloats()?,
                    vec![0.125, -2.5, 3.75]
                );
            } else {
                assert_eq!(serde_json::to_value(&response)?, original);
            }
        }
        Ok(())
    }
    #[test]
    fn PinnedEmbeddingLosslessSourceFloatNumberProjection() -> Result<(), Error> {
        let vector: EmbeddingVector = serde_json::from_value(json!([0.5, 1, 9007199254740993u64]))?;
        let projected = vector.SourceCompatibleNumbers()?;
        assert!(projected[0].is_f64());
        assert!(projected[1].is_f64());
        assert_eq!(projected[1].as_f64(), Some(1.0));
        assert_eq!(projected[2].as_u64(), Some(9007199254740993));
        assert_eq!(
            serde_json::to_value(&vector)?,
            json!([0.5, 1, 9007199254740993u64])
        );
        // The i128/u128 comparison prevents saturating float casts at signed/unsigned bounds from accepting precision loss.
        let boundary: EmbeddingVector =
            serde_json::from_value(json!([i64::MAX, i64::MIN, u64::MAX, 9007199254740994u64]))?;
        let numbers = boundary.SourceCompatibleNumbers()?;
        assert_eq!(numbers[0].as_i64(), Some(i64::MAX));
        assert!(numbers[1].is_f64());
        assert_eq!(numbers[2].as_u64(), Some(u64::MAX));
        assert!(numbers[3].is_f64());
        Ok(())
    }
    #[test]
    fn PinnedEmbeddingExplicitNullFormatsAndDefaultErrors() -> Result<(), Error> {
        for format in [
            Some(EmbeddingEncoding::Float),
            Some(EmbeddingEncoding::Base64),
            None,
        ] {
            for vectors in [vec![json!(Encoded())], vec![json!("abc")], vec![]] {
                let body = Body(vectors);
                let mut response: EmbeddingResponse = serde_json::from_value(body.clone())?;
                let data = response.data.as_ptr();
                response.NormalizeInPlace(EmbeddingDecodeMode::Explicit(format))?;
                assert_eq!(response.data.as_ptr(), data);
                assert_eq!(serde_json::to_value(response)?, body);
            }
        }
        for data in [json!([]), Value::Null] {
            let mut body = Body(vec![]);
            body["data"] = data;
            let wire: WireResponse = serde_json::from_value(body)?;
            assert!(matches!(
                wire.Parsed(false),
                Err(Error::InvalidResponse("No embedding data received"))
            ));
        }
        for (encoded, message) in [
            ("abc".to_owned(), "Invalid embedding base64"),
            (
                STANDARD.encode(b"abc"),
                "Embedding buffer length is not divisible by four",
            ),
        ] {
            let wire: WireResponse = serde_json::from_value(Body(vec![json!(encoded)]))?;
            assert!(
                matches!(wire.Parsed(false),Err(Error::InvalidResponse(error)) if error==message)
            );
        }
        Ok(())
    }
}
