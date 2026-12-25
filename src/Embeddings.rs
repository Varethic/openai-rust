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
        let mut data = self
            .data
            .ok_or(Error::InvalidResponse("No embedding data received"))?;
        if !explicitEncoding {
            if data.is_empty() {
                return Err(Error::InvalidResponse("No embedding data received"));
            }
            for item in &mut data {
                item.embedding.Normalize()?;
            }
        }
        Ok(EmbeddingResponse {
            data,
            model: self.model,
            object: self.object,
            usage: self.usage,
            additional: self.additional,
        })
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
        self.CreateRawParsed(request).await?.Parse()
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
