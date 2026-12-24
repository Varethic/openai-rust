use crate::{BinaryStream, Client, EncodeSegment, Error, RawResponse, RequestOptions, SseStream};
use reqwest::Method;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};
use std::{collections::BTreeMap, fmt, marker::PhantomData};

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(transparent)]
pub struct RequiredNullable<T>(pub Option<T>);

impl<'de, T: DeserializeOwned> Deserialize<'de> for RequiredNullable<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        if value.is_null() {
            return Ok(Self(None));
        }
        serde_json::from_value::<T>(value)
            .map(|value| Self(Some(value)))
            .map_err(serde::de::Error::custom)
    }
}

pub struct IndexedRequest<T> {
    method: Method,
    path: String,
    query: Vec<(String, String)>,
    body: Option<Value>,
    options: RequestOptions,
    betaFeatures: Option<String>,
    result: PhantomData<fn() -> T>,
}

impl<T> Clone for IndexedRequest<T> {
    fn clone(&self) -> Self {
        Self {
            method: self.method.clone(),
            path: self.path.clone(),
            query: self.query.clone(),
            body: self.body.clone(),
            options: self.options.clone(),
            betaFeatures: self.betaFeatures.clone(),
            result: PhantomData,
        }
    }
}

impl<T> fmt::Debug for IndexedRequest<T> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("IndexedRequest")
            .field("method", &self.method)
            .field("queryCount", &self.query.len())
            .field("hasBody", &self.body.is_some())
            .field("hasBetaFeatures", &self.betaFeatures.is_some())
            .finish_non_exhaustive()
    }
}

impl<T> IndexedRequest<T> {
    pub fn Method(&self) -> &Method {
        &self.method
    }
    pub fn Path(&self) -> &str {
        &self.path
    }
    pub fn Query(&self) -> &[(String, String)] {
        &self.query
    }
    pub fn Body(&self) -> Option<&Value> {
        self.body.as_ref()
    }

    pub fn WithOptions(mut self, options: RequestOptions) -> Self {
        self.options = options;
        self
    }

    fn Options(&self) -> Result<RequestOptions, Error> {
        if let Some(features) = &self.betaFeatures {
            self.options.clone().WithHeader("OpenAI-Beta", features)
        } else {
            Ok(self.options.clone())
        }
    }

    pub async fn SendRaw(&self, client: &Client) -> Result<RawResponse, Error> {
        let query = crate::Models::BorrowPairs(&self.query);
        client
            .RequestRawWithOptions(
                self.method.clone(),
                &self.path,
                &query,
                self.body.as_ref(),
                &self.Options()?,
            )
            .await
    }

    pub async fn OpenRaw(&self, client: &Client) -> Result<BinaryStream, Error> {
        let query = crate::Models::BorrowPairs(&self.query);
        client
            .OpenRawWithOptions(
                self.method.clone(),
                &self.path,
                &query,
                self.body.as_ref(),
                &self.Options()?,
            )
            .await
    }

    pub async fn OpenEvents(&self, client: &Client) -> Result<SseStream, Error> {
        let query = crate::Models::BorrowPairs(&self.query);
        client
            .OpenWithOptions(
                self.method.clone(),
                &self.path,
                &query,
                self.body.as_ref(),
                &self.Options()?,
            )
            .await
    }
}

impl<T: DeserializeOwned> IndexedRequest<T> {
    pub async fn Send(&self, client: &Client) -> Result<T, Error> {
        self.SendRaw(client).await?.Parse()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IndexedPage<T, const Opaque: bool> {
    pub data: Vec<T>,
    #[serde(default)]
    pub object: Option<String>,
    #[serde(rename = "first_id", default)]
    pub firstId: Option<String>,
    #[serde(rename = "last_id", default)]
    pub lastId: Option<String>,
    #[serde(rename = "has_more", default)]
    pub hasMore: Option<bool>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl<T: Serialize, const Opaque: bool> IndexedPage<T, Opaque> {
    pub fn NextAfter(&self) -> Result<Option<String>, Error> {
        if self.hasMore == Some(false) || self.data.is_empty() {
            return Ok(None);
        }
        if Opaque {
            if let Some(cursor) = self.lastId.as_ref().filter(|id| !id.is_empty()) {
                return Ok(Some(cursor.clone()));
            }
            return Ok(None);
        }
        if let Some(item) = self.data.last() {
            let value = serde_json::to_value(item)?;
            if let Some(id) = value
                .get("id")
                .and_then(Value::as_str)
                .filter(|id| !id.is_empty())
            {
                return Ok(Some(id.to_owned()));
            }
        }
        Ok(None)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IndexedList<T> {
    pub data: Vec<T>,
    #[serde(default)]
    pub object: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

fn QueryValue(
    pairs: &mut Vec<(String, String)>,
    name: &str,
    value: &Value,
    depth: usize,
) -> Result<(), Error> {
    if depth > 32 || pairs.len() >= 4096 {
        return Err(Error::InvalidRequest("Indexed query limit exceeded".into()));
    }
    match value {
        Value::Null => (),
        Value::Bool(value) => pairs.push((name.into(), value.to_string())),
        Value::String(value) => pairs.push((name.into(), value.clone())),
        Value::Number(value) => pairs.push((name.into(), value.to_string())),
        Value::Array(values) => {
            for value in values {
                QueryValue(pairs, name, value, depth + 1)?;
            }
        }
        Value::Object(fields) => {
            for (key, value) in fields {
                QueryValue(pairs, &format!("{name}[{key}]"), value, depth + 1)?;
            }
        }
    }
    Ok(())
}

pub(crate) struct IndexedRoute<'a> {
    pub method: Method,
    pub path: &'a str,
    pub pathArgs: &'a [(&'a str, &'a str)],
    pub fixedQuery: &'a [(&'a str, &'a str)],
    pub bodyKeys: &'a [&'a str],
    pub queryKeys: &'a [&'a str],
    pub betaKey: Option<&'a str>,
}

pub(crate) fn PrepareIndexed<T>(
    route: IndexedRoute<'_>,
    params: Value,
) -> Result<IndexedRequest<T>, Error> {
    let mut path = route.path.trim_start_matches('/').to_owned();
    for (key, value) in route.pathArgs {
        let placeholder = format!("{{{key}}}");
        if !path.contains(&placeholder) {
            return Err(Error::InvalidRequest(
                "Unknown indexed path argument".into(),
            ));
        }
        path = path.replace(&placeholder, &EncodeSegment(value)?);
    }
    if path.contains(['{', '}']) {
        return Err(Error::InvalidRequest(
            "Missing indexed path argument".into(),
        ));
    }
    let mut fields = params
        .as_object()
        .cloned()
        .ok_or_else(|| Error::InvalidRequest("Indexed params must be an object".into()))?;
    let mut body = Map::new();
    for key in route.bodyKeys {
        if let Some(value) = fields.remove(*key) {
            body.insert((*key).to_owned(), value);
        }
    }
    let mut query: Vec<(String, String)> = route
        .fixedQuery
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();
    for key in route.queryKeys {
        if let Some(value) = fields.remove(*key) {
            QueryValue(&mut query, key, &value, 0)?;
        }
    }
    let betaFeatures = if let Some(key) = route.betaKey {
        if let Some(value) = fields.remove(key) {
            if value.is_null() {
                None
            } else {
                let values = value
                    .as_array()
                    .ok_or_else(|| Error::InvalidRequest("Invalid beta features".into()))?;
                let features = values
                    .iter()
                    .map(|v| {
                        v.as_str()
                            .ok_or_else(|| Error::InvalidRequest("Invalid beta feature".into()))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                if features.is_empty() {
                    None
                } else {
                    Some(features.join(","))
                }
            }
        } else {
            None
        }
    } else {
        None
    };
    if !fields.is_empty() {
        return Err(Error::InvalidRequest(
            "Unknown indexed parameter location".into(),
        ));
    }
    let body = if route.bodyKeys.is_empty() {
        None
    } else {
        Some(Value::Object(body))
    };
    Ok(IndexedRequest {
        method: route.method,
        path,
        query,
        body,
        options: RequestOptions::default(),
        betaFeatures,
        result: PhantomData,
    })
}

#[cfg(test)]
mod Tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn IndexedWireProjectionAndRequiredNull() {
        #[derive(Deserialize)]
        struct Shape {
            value: RequiredNullable<String>,
        }
        assert!(serde_json::from_value::<Shape>(json!({})).is_err());
        assert!(
            serde_json::from_value::<Shape>(json!({"value":null}))
                .unwrap()
                .value
                .0
                .is_none()
        );
        let request:IndexedRequest<Value>=PrepareIndexed(IndexedRoute{method:Method::POST,path:"/objects/{id}",pathArgs:&[("id","a/b")],fixedQuery:&[("beta","true")],bodyKeys:&["metadata"],queryKeys:&["include","cursor"],betaKey:Some("openai-beta")},json!({"metadata":null,"include":["one","two"],"cursor":null,"openai-beta":["feature=v1"]})).unwrap();
        assert_eq!(request.Path(), "objects/a%2Fb");
        assert_eq!(request.Body(), Some(&json!({"metadata":null})));
        assert_eq!(
            request.Query(),
            [
                ("beta".into(), "true".into()),
                ("include".into(), "one".into()),
                ("include".into(), "two".into())
            ]
        );
    }

    #[test]
    fn DistinctCursorSemantics() {
        let cursor: IndexedPage<Value, false> = serde_json::from_value(
            json!({"data":[{"id":"actual"}],"last_id":"opaque","has_more":true}),
        )
        .unwrap();
        let opaque: IndexedPage<Value, true> = serde_json::from_value(
            json!({"data":[{"id":"actual"}],"last_id":"opaque","has_more":true}),
        )
        .unwrap();
        assert_eq!(cursor.NextAfter().unwrap().as_deref(), Some("actual"));
        assert_eq!(opaque.NextAfter().unwrap().as_deref(), Some("opaque"));
    }
}
