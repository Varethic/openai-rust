use crate::{BinaryStream, Client, EncodeSegment, Error, RawResponse, RequestOptions, SseStream};
use reqwest::Method;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::{
    collections::{BTreeMap, HashSet, VecDeque},
    fmt,
    marker::PhantomData,
};

pub use openai_rust_wire::RequiredNullable;

pub struct IndexedRequest<T> {
    method: Method,
    path: String,
    query: Vec<(String, String)>,
    body: Option<Value>,
    options: RequestOptions,
    betaFeatures: Option<String>,
    adminAuth: bool,
    neverRetry: bool,
    fixedAccept: Option<&'static str>,
    pinnedIdempotency: Option<String>,
    operationNotice: Option<crate::Deprecation::DeprecationNotice>,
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
            adminAuth: self.adminAuth,
            neverRetry: self.neverRetry,
            fixedAccept: self.fixedAccept,
            pinnedIdempotency: self.pinnedIdempotency.clone(),
            operationNotice: self.operationNotice,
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

    pub fn EffectiveBody(&self) -> Result<Option<Value>, Error> {
        self.options.EffectiveJson(self.body.as_ref())
    }

    /// Preserve the exact credential-free wire plan and choose a different
    /// caller-selected Serde response model. No request fields are changed.
    pub fn DecodeAs<U>(self) -> IndexedRequest<U> {
        IndexedRequest {
            method: self.method,
            path: self.path,
            query: self.query,
            body: self.body,
            options: self.options,
            betaFeatures: self.betaFeatures,
            adminAuth: self.adminAuth,
            neverRetry: self.neverRetry,
            fixedAccept: self.fixedAccept,
            pinnedIdempotency: self.pinnedIdempotency,
            operationNotice: self.operationNotice,
            result: PhantomData,
        }
    }
    pub fn WithOptions(mut self, options: RequestOptions) -> Self {
        self.options = options;
        self
    }

    pub(crate) fn AdminAuthenticated(mut self) -> Self {
        self.adminAuth = true;
        self
    }

    pub(crate) fn NeverRetry(mut self) -> Self {
        self.neverRetry = true;
        self
    }

    pub(crate) fn FixedBeta(mut self, feature: &str) -> Self {
        self.betaFeatures = Some(feature.to_owned());
        self
    }
    pub(crate) fn FixedAccept(mut self, accept: &'static str) -> Self {
        self.fixedAccept = Some(accept);
        self
    }
    pub(crate) fn PinnedIdempotency(mut self, value: Option<String>) -> Result<Self, Error> {
        if let Some(key) = &value {
            let _ = RequestOptions::New().WithIdempotencyKey(key)?;
        }
        self.pinnedIdempotency = value;
        Ok(self)
    }

    pub fn OperationNotice(&self) -> Option<crate::Deprecation::DeprecationNotice> {
        self.operationNotice
    }
    pub(crate) fn WithOperationNotice(
        mut self,
        notice: Option<crate::Deprecation::DeprecationNotice>,
    ) -> Self {
        self.operationNotice = notice;
        self
    }
    fn NotifyDeprecation(&self, client: &Client) {
        if let Some(notice) = self.operationNotice {
            client.ReportDeprecationNotice(notice);
        }
    }

    fn Options(&self, includeAccept: bool) -> Result<RequestOptions, Error> {
        let options = if self.adminAuth {
            self.options.clone().AdminAuthenticated()
        } else {
            self.options.clone()
        };
        let options = if self.neverRetry {
            options.WithMaxRetries(0)?
        } else {
            options
        };
        let options = if includeAccept {
            if let Some(accept) = self.fixedAccept {
                options.FixedAccept(accept)
            } else {
                options
            }
        } else {
            options
        };
        let options = if let Some(key) = &self.pinnedIdempotency {
            options.WithIdempotencyKey(key)?
        } else {
            options
        };
        if let Some(features) = &self.betaFeatures {
            options.WithHeader("OpenAI-Beta", features)
        } else {
            Ok(options)
        }
    }

    pub async fn SendRaw(&self, client: &Client) -> Result<RawResponse, Error> {
        self.NotifyDeprecation(client);
        let query = crate::Models::BorrowPairs(&self.query);
        client
            .RequestRawWithOptions(
                self.method.clone(),
                &self.path,
                &query,
                self.body.as_ref(),
                &self.Options(true)?,
            )
            .await
    }

    pub async fn OpenRaw(&self, client: &Client) -> Result<BinaryStream, Error> {
        self.NotifyDeprecation(client);
        let query = crate::Models::BorrowPairs(&self.query);
        client
            .OpenRawWithOptions(
                self.method.clone(),
                &self.path,
                &query,
                self.body.as_ref(),
                &self.Options(true)?,
            )
            .await
    }

    pub async fn OpenEvents(&self, client: &Client) -> Result<SseStream, Error> {
        self.NotifyDeprecation(client);
        let query = crate::Models::BorrowPairs(&self.query);
        client
            .OpenWithOptions(
                self.method.clone(),
                &self.path,
                &query,
                self.body.as_ref(),
                &self.Options(false)?,
            )
            .await
    }
}

impl<T: DeserializeOwned> IndexedRequest<T> {
    pub async fn Send(&self, client: &Client) -> Result<T, Error> {
        self.NotifyDeprecation(client);
        let query = crate::Models::BorrowPairs(&self.query);
        client
            .RequestWithOptions(
                self.method.clone(),
                &self.path,
                &query,
                self.body.as_ref(),
                &self.Options(true)?,
            )
            .await
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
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

/// Pinned NextCursorPage (after) and TokenPage (page) use a response token,
/// not a resource ID. A token-page explicit has_more can continue even when
/// data is empty, unlike ordinary cursor pages.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct IndexedNextPage<T, const Token: bool> {
    pub data: Vec<T>,
    #[serde(rename = "has_more", default)]
    pub hasMore: Option<bool>,
    #[serde(default)]
    pub next: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}
impl<T, const Token: bool> IndexedNextPage<T, Token> {
    pub fn NextQuery(&self) -> Option<(&'static str, String)> {
        if self.hasMore == Some(false)
            || (self.data.is_empty() && (!Token || self.hasMore != Some(true)))
        {
            return None;
        }
        self.next
            .as_ref()
            .filter(|value| !value.is_empty())
            .map(|value| (if Token { "page" } else { "after" }, value.clone()))
    }
}

// Bounded pager owns one existing credential/config scope and changes only the pinned continuation query key.
const MaxIndexedPages: usize = 4096;
const MaxCursorBytes: usize = 4096;
fn ValidCursor(value: &str) -> bool {
    value.len() <= MaxCursorBytes && !value.chars().any(char::is_control)
}
pub struct IndexedPages<P> {
    client: Client,
    plan: IndexedRequest<P>,
    cursorName: &'static str,
    continuation: fn(&P) -> Result<Option<String>, Error>,
    seen: HashSet<String>,
    pages: usize,
    maxPages: usize,
    finished: bool,
    failure: Option<Error>,
}
impl<P> fmt::Debug for IndexedPages<P> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("IndexedPages")
            .field("pages", &self.pages)
            .field("maxPages", &self.maxPages)
            .field("finished", &self.finished)
            .finish_non_exhaustive()
    }
}
impl<P: DeserializeOwned> IndexedPages<P> {
    fn New(
        plan: IndexedRequest<P>,
        client: &Client,
        maxPages: usize,
        cursorName: &'static str,
        continuation: fn(&P) -> Result<Option<String>, Error>,
    ) -> Result<Self, Error> {
        if maxPages == 0
            || maxPages > MaxIndexedPages
            || plan.method != Method::GET
            || plan.EffectiveBody()?.is_some()
        {
            return Err(Error::InvalidRequest(
                "Invalid bounded indexed pagination plan".into(),
            ));
        }
        let explicit = plan
            .query
            .iter()
            .filter(|(name, _)| name == cursorName)
            .map(|(_, value)| value.as_str())
            .collect::<Vec<_>>();
        let extra = plan
            .options
            .ExtraQueryValues(cursorName)
            .collect::<Vec<_>>();
        let effective = if !extra.is_empty() {
            extra
        } else if explicit.is_empty() {
            client.DefaultQueryValues(cursorName).collect::<Vec<_>>()
        } else {
            explicit
        };
        if effective.len() > 1 || effective.first().is_some_and(|value| !ValidCursor(value)) {
            return Err(Error::InvalidRequest(
                "Invalid or duplicate initial pagination cursor".into(),
            ));
        }
        let mut seen = HashSet::new();
        if let Some(value) = effective.first().filter(|value| !value.is_empty()) {
            seen.insert((*value).to_owned());
        }
        Ok(Self {
            client: client.clone(),
            plan,
            cursorName,
            continuation,
            seen,
            pages: 0,
            maxPages,
            finished: false,
            failure: None,
        })
    }
    pub fn PagesRead(&self) -> usize {
        self.pages
    }
    pub fn IsFinished(&self) -> bool {
        self.finished && self.failure.is_none()
    }
    pub fn Close(&mut self) {
        self.finished = true;
        self.failure = None;
    }
    pub async fn Next(&mut self) -> Result<Option<P>, Error> {
        if let Some(failure) = self.failure.take() {
            return Err(failure);
        }
        if self.finished {
            return Ok(None);
        }
        // Failed transport/decode leaves this exact GET plan available for caller retry.
        let page = self.plan.Send(&self.client).await?;
        self.pages += 1;
        // Deliver a fetched valid page before reporting a later cursor/limit failure.
        match (self.continuation)(&page) {
            Ok(None) => self.finished = true,
            Ok(Some(cursor)) => {
                let error = if self.pages >= self.maxPages {
                    Some(Error::Pagination("Page limit reached"))
                } else if cursor.is_empty() || !ValidCursor(&cursor) {
                    Some(Error::Pagination("Invalid continuation cursor"))
                } else if !self.seen.insert(cursor.clone()) {
                    Some(Error::Pagination("Repeated continuation cursor"))
                } else {
                    None
                };
                if let Some(error) = error {
                    self.finished = true;
                    self.failure = Some(error);
                } else if !self
                    .plan
                    .options
                    .AdvanceExtraCursor(self.cursorName, &cursor)
                {
                    self.plan.query.retain(|(name, _)| name != self.cursorName);
                    self.plan.query.push((self.cursorName.into(), cursor));
                }
            }
            Err(error) => {
                self.finished = true;
                self.failure = Some(error);
            }
        }
        Ok(Some(page))
    }
}
pub struct IndexedItems<P, T> {
    pages: IndexedPages<P>,
    items: VecDeque<T>,
    extract: fn(P) -> Vec<T>,
}
impl<P: DeserializeOwned, T> IndexedItems<P, T> {
    fn New(pages: IndexedPages<P>, extract: fn(P) -> Vec<T>) -> Self {
        Self {
            pages,
            items: VecDeque::new(),
            extract,
        }
    }
    pub fn PagesRead(&self) -> usize {
        self.pages.PagesRead()
    }
    pub fn IsFinished(&self) -> bool {
        self.items.is_empty() && self.pages.IsFinished()
    }
    pub fn Close(&mut self) {
        self.items.clear();
        self.pages.Close();
    }
    pub async fn Next(&mut self) -> Result<Option<T>, Error> {
        loop {
            if let Some(item) = self.items.pop_front() {
                return Ok(Some(item));
            }
            let Some(page) = self.pages.Next().await? else {
                return Ok(None);
            };
            self.items = (self.extract)(page).into();
        }
    }
}
impl<T: Serialize + DeserializeOwned, const Opaque: bool> IndexedRequest<IndexedPage<T, Opaque>> {
    pub fn Pages(
        self,
        client: &Client,
        maxPages: usize,
    ) -> Result<IndexedPages<IndexedPage<T, Opaque>>, Error> {
        IndexedPages::New(self, client, maxPages, "after", IndexedPage::NextAfter)
    }
    pub fn Items(
        self,
        client: &Client,
        maxPages: usize,
    ) -> Result<IndexedItems<IndexedPage<T, Opaque>, T>, Error> {
        Ok(IndexedItems::New(self.Pages(client, maxPages)?, |page| {
            page.data
        }))
    }
}
impl<T: DeserializeOwned, const Token: bool> IndexedRequest<IndexedNextPage<T, Token>> {
    pub fn Pages(
        self,
        client: &Client,
        maxPages: usize,
    ) -> Result<IndexedPages<IndexedNextPage<T, Token>>, Error> {
        IndexedPages::New(
            self,
            client,
            maxPages,
            if Token { "page" } else { "after" },
            |page| Ok(page.NextQuery().map(|(_, value)| value)),
        )
    }
    pub fn Items(
        self,
        client: &Client,
        maxPages: usize,
    ) -> Result<IndexedItems<IndexedNextPage<T, Token>, T>, Error> {
        Ok(IndexedItems::New(self.Pages(client, maxPages)?, |page| {
            page.data
        }))
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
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
        if value.is_empty() {
            return Err(Error::InvalidRequest(format!(
                "Expected a non-empty value for `{key}` but received ''"
            )));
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
        adminAuth: false,
        neverRetry: false,
        fixedAccept: None,
        pinnedIdempotency: None,
        operationNotice: None,
        result: PhantomData,
    })
}

impl<T, const Opaque: bool> fmt::Debug for IndexedPage<T, Opaque> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("IndexedPage")
            .field("itemCount", &self.data.len())
            .finish_non_exhaustive()
    }
}

impl<T, const Token: bool> fmt::Debug for IndexedNextPage<T, Token> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("IndexedNextPage")
            .field("itemCount", &self.data.len())
            .finish_non_exhaustive()
    }
}

impl<T> fmt::Debug for IndexedList<T> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("IndexedList")
            .field("itemCount", &self.data.len())
            .finish_non_exhaustive()
    }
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
