use crate::ConfigModule::{CheckedCustomHeader, CheckedHeader};
use crate::RateLimit::{Capture429, Plan429, RateLimitBudget};
use crate::RetryObservation::{
    CallFinishedEvent, CallObservation, CallObservers, CallOutcome, RetryDelaySource, RetryReason,
    RetrySchedule, RetryStopReason,
};
use crate::{
    ApiError, BinaryStream, Config, DefaultUpdate, Error, MultipartBody, SseStream, TransportKind,
};
use reqwest::{
    Method, Response, Url,
    header::{HeaderMap, HeaderValue},
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{
    fmt,
    time::{Duration, SystemTime},
};
use tokio::time::Instant;

#[derive(Clone, Default)]
pub struct RequestOptions {
    headers: HeaderMap,
    extraJson: Option<Value>,
    extraQuery: Vec<(String, String)>,
    adminAuth: bool,
    fixedAccept: Option<&'static str>,
    timeout: Option<Duration>,
    maxRetries: Option<u32>,
    idempotencyKey: Option<HeaderValue>,
    maxResponseBytes: Option<usize>,
    maxUploadBytes: Option<usize>,
    maxDownloadBytes: Option<usize>,
    maxStreamEventBytes: Option<usize>,
    rateLimitBudget: Option<RateLimitBudget>,
}

impl fmt::Debug for RequestOptions {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("RequestOptions")
            .field("headerCount", &self.headers.len())
            .field("timeout", &self.timeout)
            .field("maxRetries", &self.maxRetries)
            .field("hasIdempotencyKey", &self.idempotencyKey.is_some())
            .field("hasRateLimitBudget", &self.rateLimitBudget.is_some())
            .finish()
    }
}

impl RequestOptions {
    pub fn New() -> Self {
        Self::default()
    }
    /// Explicit per-call deadline; cannot widen a configured or prior scope.
    pub fn WithRateLimitBudget(mut self, budget: RateLimitBudget) -> Self {
        self.rateLimitBudget = RateLimitBudget::Combine(self.rateLimitBudget, Some(budget));
        self
    }

    pub(crate) fn FixedAccept(mut self, value: &'static str) -> Self {
        self.fixedAccept = Some(value);
        self
    }

    pub(crate) fn AdminAuthenticated(mut self) -> Self {
        self.adminAuth = true;
        self
    }

    pub fn WithHeader(mut self, name: &str, value: &str) -> Result<Self, Error> {
        let (name, value) = CheckedCustomHeader(name, value)?;
        self.headers.insert(name, value);
        Ok(self)
    }

    pub(crate) fn WithDefaultHeader(self, name: &str, value: &str) -> Result<Self, Error> {
        if self.headers.contains_key(name) {
            Ok(self)
        } else {
            self.WithHeader(name, value)
        }
    }

    // Explicit JSON object overlay; never ignored for non-JSON uploads.
    pub fn WithExtraJson(mut self, extra: Value) -> Result<Self, Error> {
        if !extra.is_object() {
            return Err(Error::InvalidRequest("Extra JSON must be an object".into()));
        }
        crate::Structured::CheckTree(&extra, crate::Structured::SchemaLimits::default())?;
        self.extraJson = Some(extra);
        Ok(self)
    }
    pub fn WithExtraQuery(mut self, pairs: &[(&str, &str)]) -> Result<Self, Error> {
        if pairs.len() > 256
            || pairs.iter().any(|(name, value)| {
                name.is_empty()
                    || name.len() > 1024
                    || value.len() > 8192
                    || name.chars().any(char::is_control)
                    || value.chars().any(char::is_control)
                    || name.eq_ignore_ascii_case("beta")
                    || name.eq_ignore_ascii_case("api-version")
            })
            || pairs
                .iter()
                .map(|(name, value)| name.len() + value.len())
                .sum::<usize>()
                > 128 * 1024
        {
            return Err(Error::InvalidRequest(
                "Invalid extra query pairs or reserved route key".into(),
            ));
        }
        self.extraQuery = pairs
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        Ok(self)
    }
    pub(crate) fn ExtraQueryValues<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a str> {
        self.extraQuery
            .iter()
            .filter(move |(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }
    // A pager owns a cloned request plan; advance only the winning extra cursor, never other options.
    pub(crate) fn AdvanceExtraCursor(&mut self, key: &str, cursor: &str) -> bool {
        if let Some((_, value)) = self
            .extraQuery
            .iter_mut()
            .find(|pair| pair.0.as_str() == key)
        {
            *value = cursor.to_owned();
            true
        } else {
            false
        }
    }
    pub(crate) fn EffectiveJson(&self, body: Option<&Value>) -> Result<Option<Value>, Error> {
        let Some(extra) = self.extraJson.as_ref() else {
            return Ok(body.cloned());
        };
        let mut effective = match body {
            None => serde_json::Map::new(),
            Some(Value::Object(fields)) => fields.clone(),
            _ => {
                return Err(Error::InvalidRequest(
                    "Extra JSON requires an object request body".into(),
                ));
            }
        };
        let patch = extra
            .as_object()
            .ok_or(Error::InvalidRequest("Extra JSON must be an object".into()))?;
        effective.extend(
            patch
                .iter()
                .map(|(key, value)| (key.clone(), value.clone())),
        );
        let effective = Value::Object(effective);
        crate::Structured::CheckTree(
            &effective,
            crate::Structured::SchemaLimits {
                maxBytes: 16 * 1024 * 1024,
                ..Default::default()
            },
        )?;
        Ok(Some(effective))
    }

    pub fn WithTimeout(mut self, timeout: Duration) -> Result<Self, Error> {
        if timeout.is_zero() || timeout > Duration::from_secs(86400) {
            return Err(Error::InvalidRequest("Invalid per-request timeout".into()));
        }
        self.timeout = Some(timeout);
        Ok(self)
    }

    pub fn WithMaxRetries(mut self, count: u32) -> Result<Self, Error> {
        if count > 10 {
            return Err(Error::InvalidRequest(
                "Retry count must not exceed 10".into(),
            ));
        }
        self.maxRetries = Some(count);
        Ok(self)
    }

    pub fn WithMaxResponseBytes(mut self, limit: usize) -> Result<Self, Error> {
        if limit == 0 || limit > 128 * 1024 * 1024 {
            return Err(Error::InvalidRequest(
                "Invalid per-call response byte limit".into(),
            ));
        }
        self.maxResponseBytes = Some(limit);
        Ok(self)
    }

    pub fn WithMaxUploadBytes(mut self, limit: usize) -> Result<Self, Error> {
        if limit == 0 || limit > 128 * 1024 * 1024 {
            return Err(Error::InvalidRequest(
                "Invalid per-call upload byte limit".into(),
            ));
        }
        self.maxUploadBytes = Some(limit);
        Ok(self)
    }

    pub fn WithMaxDownloadBytes(mut self, limit: usize) -> Result<Self, Error> {
        if limit == 0 || limit > 2 * 1024 * 1024 * 1024usize {
            return Err(Error::InvalidRequest(
                "Invalid per-call download byte limit".into(),
            ));
        }
        self.maxDownloadBytes = Some(limit);
        Ok(self)
    }

    pub fn WithMaxStreamEventBytes(mut self, limit: usize) -> Result<Self, Error> {
        if limit == 0 || limit > 32 * 1024 * 1024 {
            return Err(Error::InvalidRequest(
                "Invalid per-call SSE event byte limit".into(),
            ));
        }
        self.maxStreamEventBytes = Some(limit);
        Ok(self)
    }

    fn ResponseLimit(&self, config: &Config) -> usize {
        self.maxResponseBytes
            .unwrap_or(config.maxResponseBytes)
            .min(config.maxResponseBytes)
    }

    fn UploadLimit(&self, config: &Config) -> usize {
        self.maxUploadBytes
            .unwrap_or(config.maxUploadBytes)
            .min(config.maxUploadBytes)
    }

    fn DownloadLimit(&self, config: &Config) -> usize {
        self.maxDownloadBytes
            .unwrap_or(config.maxDownloadBytes)
            .min(config.maxDownloadBytes)
    }

    fn EventLimit(&self, config: &Config) -> usize {
        self.maxStreamEventBytes
            .unwrap_or(config.maxStreamEventBytes)
            .min(config.maxStreamEventBytes)
    }

    // A stable caller-supplied key explicitly enables retrying mutations.
    pub fn HasIdempotencyKey(&self) -> bool {
        self.idempotencyKey.is_some()
    }
    pub fn WithIdempotencyKey(mut self, key: &str) -> Result<Self, Error> {
        let mut value = CheckedHeader(key, "idempotency key")?;
        value.set_sensitive(true);
        self.idempotencyKey = Some(value);
        Ok(self)
    }
}

pub struct RawResponse {
    callSummary: Option<std::sync::Arc<CallFinishedEvent>>,
    pub status: reqwest::StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl fmt::Debug for RawResponse {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("RawResponse")
            .field("status", &self.status)
            .field("bodyBytes", &self.body.len())
            .finish_non_exhaustive()
    }
}

impl RawResponse {
    fn WithCallSummary(mut self, summary: std::sync::Arc<CallFinishedEvent>) -> Self {
        self.callSummary = Some(summary);
        self
    }
    pub fn CallSummary(&self) -> Option<&CallFinishedEvent> {
        self.callSummary.as_deref()
    }
    pub fn RetriesTaken(&self) -> u32 {
        self.CallSummary().map_or(0, |summary| summary.retriesSent)
    }
    pub fn Body(&self) -> &[u8] {
        &self.body
    }
    pub fn Headers(&self) -> &HeaderMap {
        &self.headers
    }
    pub fn RequestId(&self) -> Option<String> {
        RequestId(&self.headers)
    }

    pub fn Parse<T: DeserializeOwned>(&self) -> Result<T, Error> {
        let input = if self.body.is_empty() {
            b"null" as &[u8]
        } else {
            &self.body
        };
        serde_json::from_slice(input).map_err(|error| Error::FromJson(error, self.RequestId()))
    }
}

pub(crate) fn RequestId(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

pub(crate) fn EncodeSegment(value: &str) -> Result<String, Error> {
    if value.is_empty()
        || value.trim() != value
        || value == "."
        || value == ".."
        || value.contains('\\')
        || value.chars().any(char::is_control)
    {
        return Err(Error::InvalidRequest("Invalid endpoint identifier".into()));
    }
    let mut encoded = String::with_capacity(value.len());
    const Hex: &[u8; 16] = b"0123456789ABCDEF";
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            encoded.push(char::from(Hex[(byte >> 4) as usize]));
            encoded.push(char::from(Hex[(byte & 15) as usize]));
        }
    }
    Ok(encoded)
}

pub(crate) fn BuildUrl(base: &Url, path: &str, query: &[(&str, &str)]) -> Result<Url, Error> {
    if path.is_empty()
        || path.starts_with('/')
        || path.contains(['?', '#', '\\'])
        || path.chars().any(char::is_control)
        || path.split('/').any(|part| part.is_empty())
        || path.contains(':')
    {
        return Err(Error::InvalidRequest(
            "Endpoint must be a relative path".into(),
        ));
    }
    for part in path.split('/') {
        let dotDecoded = part.to_ascii_lowercase().replace("%2e", ".");
        if dotDecoded == "." || dotDecoded == ".." {
            return Err(Error::InvalidRequest(
                "Endpoint contains a traversal segment".into(),
            ));
        }
        let bytes = part.as_bytes();
        let mut index = 0;
        while index < bytes.len() {
            if bytes[index] == b'%' {
                if index + 2 >= bytes.len()
                    || !bytes[index + 1].is_ascii_hexdigit()
                    || !bytes[index + 2].is_ascii_hexdigit()
                {
                    return Err(Error::InvalidRequest("Malformed endpoint escape".into()));
                }
                index += 3;
            } else {
                index += 1;
            }
        }
    }
    let url = base
        .join(path)
        .map_err(|_| Error::InvalidRequest("Invalid endpoint path".into()))?;
    if url.origin() != base.origin()
        || !url.path().starts_with(base.path())
        || url.path() == base.path()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(Error::InvalidRequest(
            "Endpoint escapes the configured base URL".into(),
        ));
    }
    let mut url = url;
    {
        let mut pairs = url.query_pairs_mut();
        for (name, value) in query {
            if name.is_empty()
                || name.chars().any(char::is_control)
                || value.chars().any(char::is_control)
            {
                return Err(Error::InvalidRequest("Invalid query parameter".into()));
            }
            pairs.append_pair(name, value);
        }
    }
    if query.is_empty() {
        url.set_query(None);
    }
    Ok(url)
}

fn RetryJitter() -> f64 {
    use ring::rand::{SecureRandom, SystemRandom};
    let mut bytes = [0u8; 8];
    if SystemRandom::new().fill(&mut bytes).is_err() {
        return 0.0;
    }
    // Keep 53 random bits so conversion cannot round up to 1.0.
    ((u64::from_le_bytes(bytes) >> 11) as f64) / (1u64 << 53) as f64
}

async fn ReadBounded(mut response: Response, limit: usize) -> Result<RawResponse, Error> {
    let status = response.status();
    let headers = response.headers().clone();
    if response
        .content_length()
        .is_some_and(|length| length > limit as u64)
    {
        return Err(Error::ResponseTooLarge { limit, status });
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(Error::FromTransport)? {
        if chunk.len() > limit.saturating_sub(body.len()) {
            return Err(Error::ResponseTooLarge { limit, status });
        }
        body.extend_from_slice(&chunk);
    }
    Ok(RawResponse {
        callSummary: None,
        status,
        headers,
        body,
    })
}

#[derive(Clone, Copy)]
enum WireBody<'a> {
    Json(Option<&'a Value>),
    Multipart(&'a MultipartBody),
    Sdp(&'a [u8]),
}

struct CallPlan<'a> {
    method: Method,
    path: &'a str,
    query: &'a [(&'a str, &'a str)],
    body: WireBody<'a>,
    options: &'a RequestOptions,
    accept: &'static str,
}

#[derive(Clone)]
pub struct Client {
    config: Config,
    transport: reqwest::Client,
}

impl fmt::Debug for Client {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("Client")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl Client {
    // Notice delivery is pre-dispatch and never includes request parameters or credentials.
    pub(crate) fn DefaultQueryValues<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a str> {
        self.config
            .defaultQuery
            .iter()
            .filter(move |(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }
    pub(crate) fn ReportDeprecationNotice(&self, notice: crate::Deprecation::DeprecationNotice) {
        if let Some(observer) = &self.config.deprecationObserver {
            observer(notice);
        }
    }
    pub(crate) fn ReportDeprecation(&self, operation: &str) {
        if let Some(notice) = crate::Deprecation::OperationDeprecation(operation) {
            self.ReportDeprecationNotice(*notice);
        }
    }
    pub(crate) fn PrepareDeprecated<T>(
        &self,
        operation: &str,
        build: impl FnOnce() -> Result<crate::IndexedRequest<T>, Error>,
    ) -> Result<crate::IndexedRequest<T>, Error> {
        let notice = crate::Deprecation::OperationDeprecation(operation).copied();
        match build() {
            Ok(plan) => Ok(plan.WithOperationNotice(notice)),
            Err(error) => {
                if let Some(notice) = notice {
                    self.ReportDeprecationNotice(notice);
                }
                Err(error)
            }
        }
    }

    pub fn New(config: Config) -> Result<Self, Error> {
        let transport = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .no_proxy()
            .connect_timeout(Duration::from_secs(10).min(config.timeout))
            .build()
            .map_err(Error::FromTransport)?;
        Ok(Self { config, transport })
    }

    /// Preserve the same credential, origin, transport and all other options while
    /// independently merging or replacing caller-provided client defaults.
    pub fn WithDefaults(
        &self,
        headers: DefaultUpdate<'_>,
        query: DefaultUpdate<'_>,
    ) -> Result<Self, Error> {
        let config = self.config.clone().WithDefaults(headers, query)?;
        Ok(Self {
            config,
            transport: self.transport.clone(),
        })
    }

    pub fn FromEnvironment() -> Result<Self, Error> {
        Self::New(Config::FromEnvironment()?)
    }

    pub fn BaseUrl(&self) -> &Url {
        self.config.BaseUrl()
    }
    pub(crate) fn SocketConfiguration(&self) -> &Config {
        &self.config
    }

    pub(crate) fn ValidateMultipart(
        &self,
        body: &MultipartBody,
        options: &RequestOptions,
    ) -> Result<(), Error> {
        body.Validate(options.UploadLimit(&self.config))
    }
    pub fn MaxUploadBytes(&self) -> usize {
        self.config.maxUploadBytes
    }

    fn RejectExpired429(
        pending: &mut Option<ApiError>,
        budget: Option<RateLimitBudget>,
        deadline: Instant,
        observation: &mut CallObservation,
    ) -> Result<(), Error> {
        if budget.is_some_and(|scope| !scope.CanWait(Duration::ZERO, deadline))
            && let Some(error) = pending.take()
        {
            observation.Response(error.status.as_u16(), error.requestId.clone());
            observation.Stop(RetryStopReason::RetryDelayExceeded);
            return Err(Error::Api(Box::new(error)));
        }
        Ok(())
    }

    async fn Send(
        &self,
        plan: CallPlan<'_>,
        observation: &mut CallObservation,
    ) -> Result<Response, Error> {
        let CallPlan {
            method,
            path,
            query,
            body,
            options,
            accept,
        } = plan;
        // Merge explicit extensions before provider routing/signing and serialization.
        let mergedJson = match (&body, &options.extraJson) {
            (WireBody::Json(original), Some(_)) => options.EffectiveJson(*original)?,
            (_, Some(_)) => {
                return Err(Error::InvalidRequest(
                    "Extra JSON is not supported for a non-JSON upload".into(),
                ));
            }
            _ => None,
        };
        let body = if options.extraJson.is_some() {
            WireBody::Json(mergedJson.as_ref())
        } else {
            body
        };
        // Explicit request pairs replace all defaults for the exact same key.
        // Merge before provider routing/signing so that the effective URI is authoritative.
        let mut effectiveQuery = self
            .config
            .defaultQuery
            .iter()
            .filter(|(name, _)| !query.iter().any(|(key, _)| *key == name.as_str()))
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect::<Vec<_>>();
        effectiveQuery.extend_from_slice(query);
        if !options.extraQuery.is_empty() {
            effectiveQuery.retain(|(name, _)| {
                !options
                    .extraQuery
                    .iter()
                    .any(|(key, _)| key.as_str() == *name)
            });
            effectiveQuery.extend(
                options
                    .extraQuery
                    .iter()
                    .map(|(key, value)| (key.as_str(), value.as_str())),
            );
        }

        let query = effectiveQuery.as_slice();
        let mut effectiveHeaders = self.config.defaultHeaders.clone();
        for (name, value) in &options.headers {
            effectiveHeaders.insert(name.clone(), value.clone());
        }
        let url = if let Some(provider) = &self.config.provider {
            if options.adminAuth {
                return Err(Error::InvalidRequest(
                    "Provider credentials cannot authorize admin requests".into(),
                ));
            }
            let model = if provider.NeedsModel(path) {
                match body {
                    WireBody::Json(body) => match body.and_then(|v| v.get("model")) {
                        None | Some(Value::Null) => None,
                        Some(Value::String(value)) => Some(value.as_str()),
                        Some(_) => {
                            return Err(Error::InvalidRequest(
                                "Provider route model must be a string".into(),
                            ));
                        }
                    },
                    WireBody::Multipart(form) => form.UniqueText("model")?,
                    WireBody::Sdp(_) => None,
                }
            } else {
                None
            };
            let (base, query) = provider.Route(path, query, model)?;
            let pairs = query
                .iter()
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .collect::<Vec<_>>();
            BuildUrl(&base, path, &pairs)?
        } else {
            BuildUrl(&self.config.baseUrl, path, query)?
        };
        let timeout = options.timeout.unwrap_or(self.config.timeout);
        let deadline = Instant::now() + timeout;
        let budget = RateLimitBudget::Combine(self.config.rateLimitBudget, options.rateLimitBudget);
        let mut pending429: Option<ApiError> = None;
        let safeToRetry = matches!(method, Method::GET | Method::HEAD | Method::OPTIONS)
            || options.idempotencyKey.is_some();
        let retries = if safeToRetry {
            options.maxRetries.unwrap_or(self.config.maxRetries)
        } else {
            0
        };
        let authorization = if self.config.provider.is_none() {
            let mut authorization = b"Bearer ".to_vec();
            let key = if options.adminAuth {
                self.config.adminKey.as_ref().ok_or_else(|| {
                    Error::InvalidRequest("Admin API key required for this resource".into())
                })?
            } else {
                self.config.apiKey.as_ref().ok_or_else(|| {
                    Error::InvalidRequest("API key required for this resource".into())
                })?
            };
            authorization.extend_from_slice(key.as_bytes());
            let mut authorization = HeaderValue::from_bytes(&authorization)
                .map_err(|_| Error::InvalidRequest("Invalid authorization".into()))?;
            authorization.set_sensitive(true);
            Some(authorization)
        } else {
            None
        };
        let providerSigning = self
            .config
            .provider
            .as_ref()
            .is_some_and(crate::Providers::ProviderConfig::NeedsSigning);
        if providerSigning && matches!(body, WireBody::Multipart(_)) {
            return Err(Error::InvalidRequest(
                "AWS SigV4 requires replayable body bytes; multipart streams are unsupported"
                    .into(),
            ));
        }
        let json = match body {
            WireBody::Json(value) => value.map(serde_json::to_vec).transpose()?,
            WireBody::Multipart(form) => {
                form.Validate(options.UploadLimit(&self.config))?;
                None
            }
            WireBody::Sdp(bytes) => {
                if bytes.len() > options.UploadLimit(&self.config) {
                    return Err(Error::InvalidRequest(
                        "SDP upload byte limit exceeded".into(),
                    ));
                }
                None
            }
        };
        let mut attempt = 0;
        loop {
            Self::RejectExpired429(&mut pending429, budget, deadline, observation)?;
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(Error::Transport(TransportKind::Timeout));
            }
            let providerHeaders = if let Some(provider) = &self.config.provider
                && !providerSigning
            {
                let result = tokio::time::timeout(remaining, provider.Headers(&url)).await;
                Self::RejectExpired429(&mut pending429, budget, deadline, observation)?;
                result.map_err(|_| Error::Transport(TransportKind::Timeout))??
            } else {
                reqwest::header::HeaderMap::new()
            };
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(Error::Transport(TransportKind::Timeout));
            }
            let mut request = self
                .transport
                .request(method.clone(), url.clone())
                .timeout(remaining)
                .header(
                    "User-Agent",
                    concat!("openai-rust/", env!("CARGO_PKG_VERSION")),
                )
                .header("X-Stainless-Lang", "rust")
                .header("X-Stainless-Package-Version", env!("CARGO_PKG_VERSION"))
                .header("Accept", options.fixedAccept.unwrap_or(accept))
                .headers(effectiveHeaders.clone())
                .headers(providerHeaders);
            if let Some(value) = &authorization {
                request = request.header("Authorization", value.clone());
            }
            if let Some(value) = &self.config.organization {
                request = request.header("OpenAI-Organization", value.clone());
            }
            if let Some(value) = &self.config.project {
                request = request.header("OpenAI-Project", value.clone());
            }
            if let Some(value) = &options.idempotencyKey {
                request = request.header("Idempotency-Key", value.clone());
            }
            if let Some(json) = &json {
                request = request
                    .header("Content-Type", "application/json")
                    .body(json.clone());
            }
            if let WireBody::Multipart(form) = body {
                request = request.multipart(form.BuildForm(options.UploadLimit(&self.config))?);
            }
            if let WireBody::Sdp(bytes) = body {
                request = request
                    .header("Content-Type", "application/sdp")
                    .body(bytes.to_vec());
            }
            let response = if providerSigning {
                let mut request = request.build().map_err(Error::FromTransport)?;
                let provider = self
                    .config
                    .provider
                    .as_ref()
                    .ok_or_else(|| Error::InvalidRequest("Missing signing provider".into()))?;
                let result =
                    tokio::time::timeout_at(deadline, provider.SignRequest(&mut request)).await;
                Self::RejectExpired429(&mut pending429, budget, deadline, observation)?;
                result.map_err(|_| Error::Transport(TransportKind::Timeout))??;
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    return Err(Error::Transport(TransportKind::Timeout));
                }
                *request.timeout_mut() = Some(remaining);
                Self::RejectExpired429(&mut pending429, budget, deadline, observation)?;
                pending429 = None;
                observation.BeginSend();
                self.transport.execute(request).await
            } else {
                Self::RejectExpired429(&mut pending429, budget, deadline, observation)?;
                pending429 = None;
                observation.BeginSend();
                request.send().await
            };
            match response {
                Ok(response) => {
                    observation.Response(response.status().as_u16(), RequestId(response.headers()));
                    if response.status().is_success() {
                        return Ok(response);
                    }
                    // An explicit immutable scope can relax only HTTP 429's
                    // ordinary server-delay cap, never mutation replay policy or
                    // the request's own deadline. Keep the complete original
                    // response when possible until the next real dispatch.
                    if response.status().as_u16() == 429
                        && let Some(scope) = budget
                    {
                        let now = SystemTime::now();
                        let plan = if !safeToRetry {
                            Err(RetryStopReason::NonRetryable)
                        } else if attempt >= retries {
                            Err(RetryStopReason::RetriesExhausted)
                        } else {
                            Plan429(
                                scope,
                                response.headers(),
                                attempt,
                                RetryJitter(),
                                now,
                                deadline,
                            )
                        };
                        let window = scope.CaptureWindow(
                            plan.as_ref().ok().map(|wait| wait.Delay(now)),
                            deadline,
                        );
                        let original = Capture429(
                            response,
                            scope,
                            options.ResponseLimit(&self.config),
                            window,
                        )
                        .await;
                        let wait = match plan {
                            Ok(wait) => wait,
                            Err(stop) => {
                                observation.Stop(stop);
                                return Err(Error::Api(Box::new(original)));
                            }
                        };
                        let planned = wait.Delay(SystemTime::now());
                        if !scope.CanWait(planned, deadline) {
                            observation.Stop(RetryStopReason::RetryDelayExceeded);
                            return Err(Error::Api(Box::new(original)));
                        }
                        observation.BeforeRetry(RetrySchedule {
                            attempt,
                            maxRetries: retries,
                            reason: RetryReason::Http,
                            serverDelay: wait.serverDelay,
                            planned,
                            source: wait.source,
                        })?;
                        // Relative hints remain relative; HTTP-date delay
                        // accounts for time spent in the user observer.
                        let delay = wait.Delay(SystemTime::now());
                        if !scope.CanWait(delay, deadline) {
                            observation.Stop(RetryStopReason::RetryDelayExceeded);
                            return Err(Error::Api(Box::new(original)));
                        }
                        pending429 = Some(original);
                        observation.Wait(delay).await;
                        attempt += 1;
                        continue;
                    }
                    let now = SystemTime::now();
                    let advice = crate::RetryPolicyModule::Plan(
                        response.status(),
                        response.headers(),
                        attempt,
                        now,
                        if attempt < retries {
                            RetryJitter()
                        } else {
                            0.0
                        },
                    );
                    if let Some(delay) = advice.WaitDuration() {
                        if !safeToRetry {
                            observation.Stop(RetryStopReason::NonRetryable);
                        } else if attempt >= retries {
                            observation.Stop(RetryStopReason::RetriesExhausted);
                        } else if delay >= deadline.saturating_duration_since(Instant::now()) {
                            observation.Stop(RetryStopReason::RetryDelayExceeded);
                        } else {
                            let hint = crate::RetryPolicyModule::RetryHint(response.headers(), now);
                            let source = if hint
                                .seconds
                                .is_some_and(|v| v.is_finite() && v > 0.0 && v <= 120.0)
                            {
                                match hint.source {
                                    crate::RetryPolicyModule::DelaySource::Millis => {
                                        RetryDelaySource::RetryAfterMs
                                    }
                                    crate::RetryPolicyModule::DelaySource::Seconds => {
                                        RetryDelaySource::RetryAfter
                                    }
                                    crate::RetryPolicyModule::DelaySource::Backoff => {
                                        RetryDelaySource::Backoff
                                    }
                                }
                            } else {
                                RetryDelaySource::Backoff
                            };
                            observation.BeforeRetry(RetrySchedule {
                                attempt,
                                maxRetries: retries,
                                reason: RetryReason::Http,
                                serverDelay: hint.seconds,
                                planned: delay,
                                source,
                            })?;
                            if delay >= deadline.saturating_duration_since(Instant::now()) {
                                observation.Stop(RetryStopReason::RetryDelayExceeded);
                            } else {
                                drop(response);
                                observation.Wait(delay).await;
                                attempt += 1;
                                continue;
                            }
                        }
                    } else {
                        observation.Stop(match advice {
                            crate::RetryPolicyModule::Advice::Stop(
                                crate::RetryPolicyModule::StopReason::NonRetryable,
                            ) => RetryStopReason::NonRetryable,
                            crate::RetryPolicyModule::Advice::Stop(
                                crate::RetryPolicyModule::StopReason::RetryDelayExceeded,
                            ) => RetryStopReason::RetryDelayExceeded,
                            _ => RetryStopReason::Error,
                        });
                    }
                    let reply = ReadBounded(response, options.ResponseLimit(&self.config)).await?;
                    return Err(Error::Api(Box::new(
                        ApiError::New(reply.status, reply.RequestId(), reply.body)
                            .WithHeaders(reply.headers),
                    )));
                }
                Err(cause) => {
                    let error = Error::FromTransport(cause);
                    let retryReason = match &error {
                        Error::Transport(TransportKind::Connection) => {
                            Some(RetryReason::Connection)
                        }
                        Error::Transport(TransportKind::Timeout) => Some(RetryReason::Timeout),
                        _ => None,
                    };
                    if let Some(reason) = retryReason {
                        if !safeToRetry {
                            observation.Stop(RetryStopReason::NonRetryable);
                        } else if attempt >= retries {
                            observation.Stop(RetryStopReason::RetriesExhausted);
                        } else {
                            let delay =
                                crate::RetryPolicyModule::ConnectionDelay(attempt, RetryJitter());
                            if delay < deadline.saturating_duration_since(Instant::now()) {
                                observation.BeforeRetry(RetrySchedule {
                                    attempt,
                                    maxRetries: retries,
                                    reason,
                                    serverDelay: None,
                                    planned: delay,
                                    source: RetryDelaySource::Backoff,
                                })?;
                                if delay < deadline.saturating_duration_since(Instant::now()) {
                                    observation.Wait(delay).await;
                                    attempt += 1;
                                    continue;
                                }
                            }
                            observation.Stop(RetryStopReason::RetryDelayExceeded);
                        }
                    }
                    return Err(error);
                }
            }
        }
    }

    pub fn WithCallObservers(&self, observers: CallObservers) -> Self {
        let mut client = self.clone();
        client.config.callObservers = observers;
        client
    }
    /// New scoped client shares the underlying transport and credentials.
    pub fn WithRateLimitBudget(&self, budget: RateLimitBudget) -> Self {
        let mut client = self.clone();
        client.config = client.config.WithRateLimitBudget(budget);
        client
    }
    pub fn WithoutRateLimitBudget(&self) -> Self {
        let mut client = self.clone();
        client.config = client.config.WithoutRateLimitBudget();
        client
    }

    async fn Execute<T, F, Fut>(
        &self,
        plan: CallPlan<'_>,
        finalize: F,
    ) -> Result<(T, std::sync::Arc<CallFinishedEvent>), Error>
    where
        F: FnOnce(Response) -> Fut,
        Fut: std::future::Future<Output = Result<T, Error>>,
    {
        let mut observation = CallObservation::New(self.config.callObservers.clone());
        let result = match self.Send(plan, &mut observation).await {
            Ok(response) => finalize(response).await,
            Err(error) => Err(error),
        };
        let outcome = match &result {
            Ok(_) => CallOutcome::Success,
            Err(Error::Cancelled) => CallOutcome::Cancelled,
            Err(_) => CallOutcome::Error,
        };
        let summary = observation.Finish(outcome);
        result.map(|value| (value, summary))
    }
    async fn ExecuteRaw(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: WireBody<'_>,
        options: &RequestOptions,
        accept: &'static str,
    ) -> Result<RawResponse, Error> {
        let limit = options.ResponseLimit(&self.config);
        let (response, summary) = self
            .Execute(
                CallPlan {
                    method,
                    path,
                    query,
                    body,
                    options,
                    accept,
                },
                |response| ReadBounded(response, limit),
            )
            .await?;
        Ok(response.WithCallSummary(summary))
    }
    async fn ExecuteTyped<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: WireBody<'_>,
        options: &RequestOptions,
    ) -> Result<T, Error> {
        let limit = options.ResponseLimit(&self.config);
        let (value, _) = self
            .Execute(
                CallPlan {
                    method,
                    path,
                    query,
                    body,
                    options,
                    accept: "application/json",
                },
                |response| async move { ReadBounded(response, limit).await?.Parse() },
            )
            .await?;
        Ok(value)
    }
    async fn ExecuteTransform<T, F>(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: WireBody<'_>,
        options: &RequestOptions,
        parse: F,
    ) -> Result<T, Error>
    where
        F: FnOnce(RawResponse) -> Result<T, Error>,
    {
        let limit = options.ResponseLimit(&self.config);
        let (value, _) = self
            .Execute(
                CallPlan {
                    method,
                    path,
                    query,
                    body,
                    options,
                    accept: "application/json",
                },
                |response| async move { parse(ReadBounded(response, limit).await?) },
            )
            .await?;
        Ok(value)
    }
    pub(crate) async fn RequestTransform<T, F>(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
        options: &RequestOptions,
        parse: F,
    ) -> Result<T, Error>
    where
        F: FnOnce(RawResponse) -> Result<T, Error>,
    {
        self.ExecuteTransform(method, path, query, WireBody::Json(body), options, parse)
            .await
    }
    pub(crate) async fn RequestMultipartTransform<T, F>(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: &MultipartBody,
        options: &RequestOptions,
        parse: F,
    ) -> Result<T, Error>
    where
        F: FnOnce(RawResponse) -> Result<T, Error>,
    {
        self.ExecuteTransform(
            method,
            path,
            query,
            WireBody::Multipart(body),
            options,
            parse,
        )
        .await
    }
    pub(crate) async fn RequestSdpTyped<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &[u8],
        options: &RequestOptions,
    ) -> Result<T, Error> {
        self.ExecuteTyped(Method::POST, path, &[], WireBody::Sdp(body), options)
            .await
    }

    async fn ExecuteOpenBinary(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: WireBody<'_>,
        options: &RequestOptions,
        accept: &'static str,
    ) -> Result<BinaryStream, Error> {
        let limit = options.DownloadLimit(&self.config);
        let (stream, summary) = self
            .Execute(
                CallPlan {
                    method,
                    path,
                    query,
                    body,
                    options,
                    accept,
                },
                |response| async move { BinaryStream::New(response, limit) },
            )
            .await?;
        Ok(stream.WithCallSummary(summary))
    }
    async fn ExecuteOpenSse(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: WireBody<'_>,
        options: &RequestOptions,
    ) -> Result<SseStream, Error> {
        let limit = options.EventLimit(&self.config);
        let (stream, summary) = self
            .Execute(
                CallPlan {
                    method,
                    path,
                    query,
                    body,
                    options,
                    accept: "text/event-stream",
                },
                |response| async move { SseStream::New(response, limit) },
            )
            .await?;
        Ok(stream.WithCallSummary(summary))
    }

    pub(crate) fn ConfiguredWebhookVerifier(
        &self,
    ) -> Option<std::sync::Arc<crate::Webhook::WebhookVerifier>> {
        self.config.webhookVerifier.clone()
    }

    pub async fn RequestRaw(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Result<RawResponse, Error> {
        self.RequestRawWithOptions(method, path, query, body, &RequestOptions::default())
            .await
    }

    pub async fn RequestRawWithOptions(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
        options: &RequestOptions,
    ) -> Result<RawResponse, Error> {
        self.ExecuteRaw(
            method,
            path,
            query,
            WireBody::Json(body),
            options,
            "application/json",
        )
        .await
    }

    pub async fn Request<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Result<T, Error> {
        self.RequestWithOptions(method, path, query, body, &RequestOptions::default())
            .await
    }

    pub async fn RequestWithOptions<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
        options: &RequestOptions,
    ) -> Result<T, Error> {
        self.ExecuteTyped(method, path, query, WireBody::Json(body), options)
            .await
    }

    pub async fn Open(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Result<SseStream, Error> {
        self.OpenWithOptions(method, path, query, body, &RequestOptions::default())
            .await
    }

    pub async fn OpenWithOptions(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
        options: &RequestOptions,
    ) -> Result<SseStream, Error> {
        self.ExecuteOpenSse(method, path, query, WireBody::Json(body), options)
            .await
    }

    pub async fn RequestMultipartRaw(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: &MultipartBody,
    ) -> Result<RawResponse, Error> {
        self.RequestMultipartRawWithOptions(method, path, query, body, &RequestOptions::default())
            .await
    }

    pub async fn RequestMultipartRawWithOptions(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: &MultipartBody,
        options: &RequestOptions,
    ) -> Result<RawResponse, Error> {
        self.ExecuteRaw(
            method,
            path,
            query,
            WireBody::Multipart(body),
            options,
            "application/json",
        )
        .await
    }

    pub(crate) async fn OpenMultipartRawWithOptions(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: &MultipartBody,
        options: &RequestOptions,
    ) -> Result<BinaryStream, Error> {
        self.ExecuteOpenBinary(
            method,
            path,
            query,
            WireBody::Multipart(body),
            options,
            "application/json",
        )
        .await
    }

    pub(crate) async fn RequestSdpRaw(
        &self,
        path: &str,
        body: &[u8],
        options: &RequestOptions,
    ) -> Result<RawResponse, Error> {
        self.ExecuteRaw(
            Method::POST,
            path,
            &[],
            WireBody::Sdp(body),
            options,
            "application/sdp",
        )
        .await
    }

    pub(crate) async fn OpenSdpRaw(
        &self,
        path: &str,
        body: &[u8],
        options: &RequestOptions,
    ) -> Result<BinaryStream, Error> {
        self.ExecuteOpenBinary(
            Method::POST,
            path,
            &[],
            WireBody::Sdp(body),
            options,
            "application/sdp",
        )
        .await
    }

    pub async fn RequestMultipart<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: &MultipartBody,
    ) -> Result<T, Error> {
        self.RequestMultipartWithOptions(method, path, query, body, &RequestOptions::default())
            .await
    }

    pub async fn RequestMultipartWithOptions<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: &MultipartBody,
        options: &RequestOptions,
    ) -> Result<T, Error> {
        self.ExecuteTyped(method, path, query, WireBody::Multipart(body), options)
            .await
    }

    pub async fn RequestBinary(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Result<RawResponse, Error> {
        self.RequestBinaryWithOptions(method, path, query, body, &RequestOptions::default())
            .await
    }

    pub async fn RequestBinaryWithOptions(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
        options: &RequestOptions,
    ) -> Result<RawResponse, Error> {
        self.ExecuteRaw(
            method,
            path,
            query,
            WireBody::Json(body),
            options,
            "application/binary",
        )
        .await
    }

    pub async fn OpenBinary(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Result<BinaryStream, Error> {
        self.OpenBinaryWithOptions(method, path, query, body, &RequestOptions::default())
            .await
    }

    pub async fn OpenBinaryWithOptions(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
        options: &RequestOptions,
    ) -> Result<BinaryStream, Error> {
        self.ExecuteOpenBinary(
            method,
            path,
            query,
            WireBody::Json(body),
            options,
            "application/binary",
        )
        .await
    }

    pub async fn OpenMultipart(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: &MultipartBody,
    ) -> Result<SseStream, Error> {
        self.OpenMultipartWithOptions(method, path, query, body, &RequestOptions::default())
            .await
    }

    pub async fn OpenMultipartWithOptions(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: &MultipartBody,
        options: &RequestOptions,
    ) -> Result<SseStream, Error> {
        self.ExecuteOpenSse(method, path, query, WireBody::Multipart(body), options)
            .await
    }

    pub async fn RequestOctetStream(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Result<RawResponse, Error> {
        self.RequestOctetStreamWithOptions(method, path, query, body, &RequestOptions::default())
            .await
    }

    pub async fn RequestOctetStreamWithOptions(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
        options: &RequestOptions,
    ) -> Result<RawResponse, Error> {
        self.ExecuteRaw(
            method,
            path,
            query,
            WireBody::Json(body),
            options,
            "application/octet-stream",
        )
        .await
    }

    pub async fn OpenOctetStream(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Result<BinaryStream, Error> {
        self.OpenOctetStreamWithOptions(method, path, query, body, &RequestOptions::default())
            .await
    }

    pub async fn OpenOctetStreamWithOptions(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
        options: &RequestOptions,
    ) -> Result<BinaryStream, Error> {
        self.ExecuteOpenBinary(
            method,
            path,
            query,
            WireBody::Json(body),
            options,
            "application/octet-stream",
        )
        .await
    }

    pub async fn OpenRawWithOptions(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
        options: &RequestOptions,
    ) -> Result<BinaryStream, Error> {
        self.ExecuteOpenBinary(
            method,
            path,
            query,
            WireBody::Json(body),
            options,
            "application/json",
        )
        .await
    }
}

#[cfg(test)]
mod Tests {
    use super::*;

    #[test]
    fn RelativeEndpointAndPercentEncoding() {
        let base = Config::New("fixture")
            .unwrap()
            .WithBaseUrl("https://example.test/v1")
            .unwrap();
        let segment = EncodeSegment("a/b +%").unwrap();
        assert_eq!(segment, "a%2Fb%20%2B%25");
        let url = BuildUrl(
            base.BaseUrl(),
            &format!("models/{segment}"),
            &[("include[]", "a b"), ("include[]", "x")],
        )
        .unwrap();
        assert_eq!(url.path(), "/v1/models/a%2Fb%20%2B%25");
        assert_eq!(
            url.query_pairs().collect::<Vec<_>>(),
            vec![
                ("include[]".into(), "a b".into()),
                ("include[]".into(), "x".into())
            ]
        );
        for path in [
            "../x",
            "/x",
            "//evil.test/x",
            "https://evil.test/",
            "%2e%2e/x",
            "models/../x",
            "models/%2e%2e/x",
            "models/%zz",
            "models?x=1",
        ] {
            assert!(BuildUrl(base.BaseUrl(), path, &[]).is_err(), "{path}");
        }
    }
}
