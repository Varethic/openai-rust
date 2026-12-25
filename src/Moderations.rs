use crate::{Client, Error, RawResponse};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModerationImageUrl {
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ModerationPart {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(rename = "image_url")]
    Image {
        #[serde(rename = "image_url")]
        imageUrl: ModerationImageUrl,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ModerationInput {
    Text(String),
    Texts(Vec<String>),
    MultiModal(Vec<ModerationPart>),
}

impl From<&str> for ModerationInput {
    fn from(text: &str) -> Self {
        Self::Text(text.into())
    }
}

impl From<String> for ModerationInput {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModerationCreateRequest {
    pub input: ModerationInput,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

impl ModerationCreateRequest {
    pub fn New(input: impl Into<ModerationInput>) -> Self {
        Self {
            input: input.into(),
            model: None,
        }
    }

    fn Body(&self) -> Result<Value, Error> {
        if self
            .model
            .as_deref()
            .is_some_and(|model| model.trim().is_empty())
        {
            return Err(Error::InvalidRequest("Model must not be empty".into()));
        }
        Ok(serde_json::to_value(self)?)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModerationResult {
    pub flagged: bool,
    pub categories: BTreeMap<String, Option<bool>>,
    #[serde(rename = "category_scores")]
    pub categoryScores: BTreeMap<String, f64>,
    #[serde(rename = "category_applied_input_types", default)]
    pub categoryAppliedInputTypes: BTreeMap<String, Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl ModerationResult {
    pub fn Category(&self, name: &str) -> Option<bool> {
        self.categories.get(name).copied().flatten()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModerationResponse {
    pub id: String,
    pub model: String,
    pub results: Vec<ModerationResult>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

pub struct ModerationsResource<'a> {
    client: &'a Client,
}

impl Client {
    pub fn Moderations(&self) -> ModerationsResource<'_> {
        ModerationsResource { client: self }
    }
}

impl ModerationsResource<'_> {
    pub async fn CreateRaw(&self, request: &ModerationCreateRequest) -> Result<RawResponse, Error> {
        let body = request.Body()?;
        self.client
            .RequestRaw(Method::POST, "moderations", &[], Some(&body))
            .await
    }

    pub async fn Create(
        &self,
        request: &ModerationCreateRequest,
    ) -> Result<ModerationResponse, Error> {
        let body = request.Body()?;
        self.client
            .Request(Method::POST, "moderations", &[], Some(&body))
            .await
    }
}

#[cfg(test)]
mod Tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn MultiModalSerializationAndCategoryAliases() -> Result<(), Error> {
        let request = ModerationCreateRequest {
            input: ModerationInput::MultiModal(vec![
                ModerationPart::Text {
                    text: "hello".into(),
                },
                ModerationPart::Image {
                    imageUrl: ModerationImageUrl {
                        url: "https://example.invalid/image".into(),
                    },
                },
            ]),
            model: Some("fixture".into()),
        };
        assert_eq!(
            request.Body()?,
            json!({
                "model":"fixture","input":[{"type":"text","text":"hello"},
                {"type":"image_url","image_url":{"url":"https://example.invalid/image"}}]
            })
        );
        let response: ModerationResponse = serde_json::from_value(json!({
            "id":"mod","model":"fixture","results":[{"flagged":false,"categories":{"self-harm/instructions":false,"illicit":null,"future":true},
                "category_scores":{"self-harm/instructions":0.1},"category_applied_input_types":{"self-harm/instructions":["text"]}}]
        }))?;
        assert_eq!(
            response.results[0].Category("self-harm/instructions"),
            Some(false)
        );
        assert_eq!(response.results[0].Category("illicit"), None);
        assert_eq!(response.results[0].Category("future"), Some(true));
        Ok(())
    }
}
