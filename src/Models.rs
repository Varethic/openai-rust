use crate::{Client, EncodeSegment, Error};
use reqwest::Method;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;
use std::collections::BTreeMap;

pub type Metadata = BTreeMap<String, String>;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Optional<T> {
    #[default]
    Missing,
    Null,
    Value(T),
}

impl<T> Optional<T> {
    pub fn IsMissing(&self) -> bool {
        matches!(self, Self::Missing)
    }

    pub fn AsValue(&self) -> Option<&T> {
        match self {
            Self::Value(value) => Some(value),
            _ => None,
        }
    }
}

impl<T: Serialize> Serialize for Optional<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Missing | Self::Null => serializer.serialize_none(),
            Self::Value(value) => value.serialize(serializer),
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Optional<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match Option::<T>::deserialize(deserializer)? {
            Some(value) => Self::Value(value),
            None => Self::Null,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PageOrder {
    Asc,
    Desc,
}

impl PageOrder {
    pub(crate) fn AsStr(self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct CursorQuery {
    pub after: Option<String>,
    pub limit: Option<u32>,
    pub order: Option<PageOrder>,
}

impl CursorQuery {
    pub(crate) fn Pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(after) = &self.after {
            pairs.push(("after".into(), after.clone()));
        }
        if let Some(limit) = self.limit {
            pairs.push(("limit".into(), limit.to_string()));
        }
        if let Some(order) = self.order {
            pairs.push(("order".into(), order.AsStr().into()));
        }
        pairs
    }
}

pub(crate) fn BorrowPairs(pairs: &[(String, String)]) -> Vec<(&str, &str)> {
    pairs
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect()
}

pub trait Identified {
    fn Id(&self) -> Option<&str>;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CursorPage<T> {
    #[serde(default)]
    pub object: Option<String>,
    pub data: Vec<T>,
    #[serde(rename = "has_more", default)]
    pub hasMore: Option<bool>,
    #[serde(rename = "first_id", default)]
    pub firstId: Option<String>,
    #[serde(rename = "last_id", default)]
    pub lastId: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl<T: Identified> CursorPage<T> {
    pub fn NextAfter(&self) -> Result<Option<&str>, Error> {
        if self.hasMore == Some(false) {
            return Ok(None);
        }
        let cursor = self
            .data
            .last()
            .and_then(Identified::Id)
            .filter(|id| !id.is_empty());
        if self.hasMore == Some(true) && cursor.is_none() {
            return Err(Error::InvalidRequest(
                "Page has_more without a usable last item ID".into(),
            ));
        }
        Ok(cursor)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub created: i64,
    pub object: String,
    #[serde(rename = "owned_by")]
    pub ownedBy: String,
    #[serde(rename = "shutdown_date", default)]
    pub shutdownDate: Option<String>,
}

impl Identified for Model {
    fn Id(&self) -> Option<&str> {
        Some(&self.id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelPage {
    pub object: String,
    pub data: Vec<Model>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: String,
}

pub struct ModelsResource<'a> {
    client: &'a Client,
}

impl Client {
    pub fn Models(&self) -> ModelsResource<'_> {
        ModelsResource { client: self }
    }
}

impl ModelsResource<'_> {
    pub async fn List(&self) -> Result<ModelPage, Error> {
        self.client.Request(Method::GET, "models", &[], None).await
    }

    pub async fn Retrieve(&self, model: &str) -> Result<Model, Error> {
        let path = format!("models/{}", EncodeSegment(model)?);
        self.client.Request(Method::GET, &path, &[], None).await
    }

    pub async fn Delete(&self, model: &str) -> Result<ModelDeleted, Error> {
        let path = format!("models/{}", EncodeSegment(model)?);
        self.client.Request(Method::DELETE, &path, &[], None).await
    }
}

#[cfg(test)]
mod Tests {
    use super::*;
    use serde_json::json;

    #[derive(Serialize, Deserialize, Default)]
    struct Presence {
        #[serde(default, skip_serializing_if = "Optional::IsMissing")]
        field: Optional<String>,
    }

    #[test]
    fn PreservesMissingNullAndValue() -> Result<(), serde_json::Error> {
        for (wire, expected) in [
            (json!({}), Optional::Missing),
            (json!({"field":null}), Optional::Null),
            (json!({"field":""}), Optional::Value(String::new())),
        ] {
            let presence: Presence = serde_json::from_value(wire.clone())?;
            assert_eq!(presence.field, expected);
            assert_eq!(serde_json::to_value(presence)?, wire);
        }
        Ok(())
    }

    #[test]
    fn CursorUsesLastItemNotOpaqueLastId() -> Result<(), Box<dyn std::error::Error>> {
        let page: CursorPage<Model> = serde_json::from_value(json!({
            "object":"list","has_more":true,"last_id":"opaque",
            "data":[{"id":"model-1","created":12,"object":"model","owned_by":"fixture"}]
        }))?;
        assert_eq!(page.NextAfter()?, Some("model-1"));
        let empty: CursorPage<Model> = serde_json::from_value(json!({
            "object":"list","has_more":true,"data":[]
        }))?;
        assert!(empty.NextAfter().is_err());
        let mut implicit = page;
        implicit.hasMore = None;
        assert_eq!(implicit.NextAfter()?, Some("model-1"));
        implicit.hasMore = Some(false);
        assert_eq!(implicit.NextAfter()?, None);
        let withoutObject: CursorPage<Model> = serde_json::from_value(json!({
            "data":[{"id":"fixture","object":"model","created":1,"owned_by":"fixture"}]
        }))?;
        assert!(withoutObject.object.is_none());
        assert_eq!(withoutObject.NextAfter()?, Some("fixture"));
        Ok(())
    }
}
