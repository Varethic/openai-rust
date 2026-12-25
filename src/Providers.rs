// Explicit origin-scoped OpenAI-compatible provider auth and route configuration.
// No ambient credential discovery or network occurs during construction.
use crate::{
    ConfigModule::{CheckedHeader, ParseBaseUrl},
    EncodeSegment, Error,
    SigV4::{
        AwsCredentials, NormalizeSigningQuery, SignAt, SigningDate, SigningRequest, SigningService,
    },
};
use reqwest::{
    Url,
    header::{HeaderMap, HeaderName, HeaderValue},
};
use std::{fmt, future::Future, pin::Pin, sync::Arc};

type TokenFuture = Pin<Box<dyn Future<Output = Result<String, Error>> + Send + 'static>>;
#[derive(Clone)]
pub struct ProviderTokenSource(Arc<dyn Fn() -> TokenFuture + Send + Sync>);
impl ProviderTokenSource {
    pub fn New<F, Fut>(getter: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<String, Error>> + Send + 'static,
    {
        Self(Arc::new(move || Box::pin(getter())))
    }
}
impl fmt::Debug for ProviderTokenSource {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("ProviderTokenSource { .. }")
    }
}
type AwsFuture = Pin<Box<dyn Future<Output = Result<AwsCredentials, Error>> + Send + 'static>>;
#[derive(Clone)]
pub struct AwsCredentialSource(Arc<dyn Fn() -> AwsFuture + Send + Sync>);
impl AwsCredentialSource {
    pub fn New<F, Fut>(getter: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<AwsCredentials, Error>> + Send + 'static,
    {
        Self(Arc::new(move || Box::pin(getter())))
    }
}
impl fmt::Debug for AwsCredentialSource {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("AwsCredentialSource { .. }")
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderAuthKind {
    Bearer,
    AzureApiKey,
    AwsSigV4,
}
#[derive(Clone)]
enum CredentialValue {
    Static(HeaderValue),
    Refresh(ProviderTokenSource),
    AwsStatic(AwsCredentials),
    AwsRefresh(AwsCredentialSource),
}
#[derive(Clone)]
pub struct ProviderCredential {
    kind: ProviderAuthKind,
    value: CredentialValue,
}
fn Key(value: &str) -> Result<HeaderValue, Error> {
    if value.trim().is_empty() {
        return Err(Error::InvalidRequest(
            "Provider credential must not be empty".into(),
        ));
    }
    if value
        .bytes()
        .any(|b| b.is_ascii_whitespace() || !b.is_ascii())
    {
        return Err(Error::InvalidRequest("Invalid provider credential".into()));
    }
    let mut header = CheckedHeader(value, "provider credential")?;
    header.set_sensitive(true);
    Ok(header)
}
impl ProviderCredential {
    pub fn Bearer(value: &str) -> Result<Self, Error> {
        Ok(Self {
            kind: ProviderAuthKind::Bearer,
            value: CredentialValue::Static(Key(value)?),
        })
    }
    pub fn AzureKey(value: &str) -> Result<Self, Error> {
        Ok(Self {
            kind: ProviderAuthKind::AzureApiKey,
            value: CredentialValue::Static(Key(value)?),
        })
    }
    pub fn Refreshable(kind: ProviderAuthKind, source: ProviderTokenSource) -> Self {
        Self {
            kind,
            value: CredentialValue::Refresh(source),
        }
    }
    pub fn AwsSigV4(credentials: AwsCredentials) -> Self {
        Self {
            kind: ProviderAuthKind::AwsSigV4,
            value: CredentialValue::AwsStatic(credentials),
        }
    }
    pub fn RefreshableAws(source: AwsCredentialSource) -> Self {
        Self {
            kind: ProviderAuthKind::AwsSigV4,
            value: CredentialValue::AwsRefresh(source),
        }
    }
    fn Validate(&self) -> Result<(), Error> {
        let isAws = matches!(
            &self.value,
            CredentialValue::AwsStatic(_) | CredentialValue::AwsRefresh(_)
        );
        if isAws != (self.kind == ProviderAuthKind::AwsSigV4) {
            return Err(Error::InvalidRequest(
                "Use the explicit AWS credential source for SigV4".into(),
            ));
        }
        Ok(())
    }
    async fn ResolveAws(&self) -> Result<AwsCredentials, Error> {
        match &self.value {
            CredentialValue::AwsStatic(v) => Ok(v.clone()),
            CredentialValue::AwsRefresh(source) => (source.0)()
                .await
                .map_err(|_| Error::InvalidRequest("AWS credential callback failed".into())),
            _ => Err(Error::InvalidRequest(
                "AWS signing credential required".into(),
            )),
        }
    }
    pub fn Kind(&self) -> ProviderAuthKind {
        self.kind
    }
    async fn Headers(&self) -> Result<HeaderMap, Error> {
        let secret = match &self.value {
            CredentialValue::Static(value) => value.clone(),
            CredentialValue::Refresh(getter) => {
                let result = (getter.0)().await.map_err(|_| {
                    Error::InvalidRequest("Provider credential callback failed".into())
                })?;
                Key(&result)?
            }
            _ => {
                return Err(Error::InvalidRequest(
                    "AWS SigV4 requires request-body signing".into(),
                ));
            }
        };
        let (name, value) = match self.kind {
            ProviderAuthKind::AzureApiKey => (HeaderName::from_static("api-key"), secret),
            ProviderAuthKind::AwsSigV4 => {
                return Err(Error::InvalidRequest(
                    "AWS SigV4 requires request-body signing".into(),
                ));
            }
            ProviderAuthKind::Bearer => {
                let mut bytes = b"Bearer ".to_vec();
                bytes.extend_from_slice(secret.as_bytes());
                let mut value = HeaderValue::from_bytes(&bytes)
                    .map_err(|_| Error::InvalidRequest("Invalid provider credential".into()))?;
                value.set_sensitive(true);
                (HeaderName::from_static("authorization"), value)
            }
        };
        let mut headers = HeaderMap::new();
        headers.insert(name, value);
        Ok(headers)
    }
}
impl fmt::Debug for ProviderCredential {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("ProviderCredential")
            .field("kind", &self.kind)
            .field("value", &"[redacted]")
            .finish()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BedrockEndpoint {
    Mantle,
    Runtime,
}
#[derive(Clone)]
enum Routing {
    Azure {
        root: Url,
        deployment: Option<String>,
        apiVersion: String,
    },
    Bedrock {
        endpoint: BedrockEndpoint,
        region: String,
    },
    Vertex,
}
#[derive(Clone)]
pub struct ProviderConfig {
    base: Url,
    routing: Routing,
    credential: ProviderCredential,
}
impl fmt::Debug for ProviderConfig {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("ProviderConfig")
            .field("name", &self.Name())
            .field("origin", &self.base.origin().ascii_serialization())
            .field("credential", &self.credential)
            .finish_non_exhaustive()
    }
}
fn Invalid() -> Error {
    Error::InvalidRequest("Invalid provider configuration".into())
}
fn ApiVersion(value: &str) -> Result<(), Error> {
    if value.is_empty()
        || value.len() > 128
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b))
    {
        return Err(Invalid());
    }
    Ok(())
}
fn DeploymentEndpoint(path: &str) -> bool {
    matches!(
        path,
        "completions"
            | "chat/completions"
            | "embeddings"
            | "audio/transcriptions"
            | "audio/translations"
            | "audio/speech"
            | "images/generations"
            | "images/edits"
    )
}
fn DeploymentBase(root: &Url, deployment: &str) -> Result<Url, Error> {
    if matches!(deployment, "." | "..") {
        return Err(Error::InvalidRequest(
            "Provider deployment dot-segment forbidden".into(),
        ));
    }
    root.join(&format!("deployments/{}/", EncodeSegment(deployment)?))
        .map_err(|_| Invalid())
}
fn Region(value: &str) -> bool {
    if value.len() > 64 {
        return false;
    }
    let parts = value.split('-').collect::<Vec<_>>();
    parts.len() >= 3
        && (2..=8).contains(&parts[0].len())
        && parts[0].bytes().all(|b| b.is_ascii_lowercase())
        && parts[1..parts.len() - 1].iter().all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
        && parts
            .last()
            .is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}
fn RuntimeDns(region: &str) -> (&'static str, &'static str) {
    if region.starts_with("cn-") {
        ("amazonaws.com.cn", "api.amazonwebservices.com.cn")
    } else if region.starts_with("eusc-") {
        ("amazonaws.eu", "api.amazonwebservices.eu")
    } else if region.starts_with("us-iso-") {
        ("c2s.ic.gov", "api.aws.ic.gov")
    } else if region.starts_with("us-isob-") {
        ("sc2s.sgov.gov", "api.aws.scloud")
    } else if region.starts_with("eu-isoe-") {
        ("cloud.adc-e.uk", "api.cloud-aws.adc-e.uk")
    } else if region.starts_with("us-isof-") {
        ("csp.hci.ic.gov", "api.aws.hci.ic.gov")
    } else {
        ("amazonaws.com", "api.aws")
    }
}
fn BedrockHost(host: &str) -> Option<(BedrockEndpoint, String)> {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let (service, rest) = host.split_once('.')?;
    let (region, suffix) = rest.split_once('.')?;
    if !Region(region) {
        return None;
    }
    if service == "bedrock-mantle" && suffix == "api.aws" {
        return Some((BedrockEndpoint::Mantle, region.into()));
    }
    let (first, second) = RuntimeDns(region);
    if matches!(service, "bedrock-runtime" | "bedrock-runtime-fips")
        && (suffix == first || suffix == second)
    {
        return Some((BedrockEndpoint::Runtime, region.into()));
    }
    None
}
fn NormalizeBedrock(url: &str) -> Result<Url, Error> {
    let mut base = ParseBaseUrl(url)?;
    // An explicit full Responses subresource URL denotes its containing API root.
    let parts = base.path().split('/').collect::<Vec<_>>();
    if let Some(i) = parts.iter().position(|p| *p == "responses") {
        let new = format!("{}/", parts[..i].join("/"));
        base.set_path(if new.is_empty() { "/" } else { &new });
    }
    Ok(base)
}
impl ProviderConfig {
    pub fn Azure(
        endpoint: &str,
        apiVersion: &str,
        deployment: Option<&str>,
        credential: ProviderCredential,
    ) -> Result<Self, Error> {
        credential.Validate()?;
        if credential.kind == ProviderAuthKind::AwsSigV4 {
            return Err(Invalid());
        }
        ApiVersion(apiVersion)?;
        let endpoint = ParseBaseUrl(endpoint)?;
        let root = endpoint.join("openai/").map_err(|_| Invalid())?;
        let base = match deployment {
            Some(name) => DeploymentBase(&root, name)?,
            None => root.clone(),
        };
        Ok(Self {
            base,
            routing: Routing::Azure {
                root,
                deployment: deployment.map(str::to_owned),
                apiVersion: apiVersion.into(),
            },
            credential,
        })
    }
    pub fn Bedrock(
        endpoint: BedrockEndpoint,
        region: &str,
        baseUrl: Option<&str>,
        credential: ProviderCredential,
    ) -> Result<Self, Error> {
        if !Region(region) {
            return Err(Error::InvalidRequest(
                "Bedrock AWS region is invalid".into(),
            ));
        }
        credential.Validate()?;
        if !matches!(
            credential.kind,
            ProviderAuthKind::Bearer | ProviderAuthKind::AwsSigV4
        ) {
            return Err(Invalid());
        }
        let base = if let Some(url) = baseUrl {
            let value = NormalizeBedrock(url)?;
            if let Some((family, actualRegion)) = value.host_str().and_then(BedrockHost)
                && (family != endpoint || actualRegion != region || value.scheme() != "https")
            {
                return Err(Error::InvalidRequest(
                    "Bedrock canonical endpoint region or family mismatch".into(),
                ));
            }
            value
        } else {
            let host = match endpoint {
                BedrockEndpoint::Mantle => format!("bedrock-mantle.{region}.api.aws"),
                BedrockEndpoint::Runtime => {
                    format!("bedrock-runtime.{region}.{}", RuntimeDns(region).0)
                }
            };
            ParseBaseUrl(&format!("https://{host}/openai/v1"))?
        };
        Ok(Self {
            base,
            routing: Routing::Bedrock {
                endpoint,
                region: region.into(),
            },
            credential,
        })
    }
    pub fn Vertex(
        project: Option<&str>,
        location: Option<&str>,
        baseUrl: Option<&str>,
        credential: ProviderCredential,
    ) -> Result<Self, Error> {
        credential.Validate()?;
        if credential.kind != ProviderAuthKind::Bearer {
            return Err(Invalid());
        }
        let base = if let Some(url) = baseUrl {
            ParseBaseUrl(url)?
        } else {
            let project = project.ok_or_else(Invalid)?;
            let location = location.ok_or_else(Invalid)?;
            if project.is_empty()
                || project.len() > 256
                || !project.as_bytes()[0].is_ascii_alphanumeric()
                    && !b"_-".contains(&project.as_bytes()[0])
                || !project
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.:-".contains(&b))
            {
                return Err(Error::InvalidRequest(
                    "Vertex requires a valid project ID".into(),
                ));
            }
            if location.is_empty()
                || location.len() > 64
                || !location
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            {
                return Err(Invalid());
            }
            let host = if location == "global" {
                "aiplatform.googleapis.com".into()
            } else {
                format!("{location}-aiplatform.googleapis.com")
            };
            ParseBaseUrl(&format!(
                "https://{host}/v1/projects/{project}/locations/{location}/publishers/openai/v1"
            ))?
        };
        Ok(Self {
            base,
            routing: Routing::Vertex,
            credential,
        })
    }
    pub fn Name(&self) -> &'static str {
        match self.routing {
            Routing::Azure { .. } => "azure",
            Routing::Bedrock { .. } => "bedrock",
            Routing::Vertex => "vertex",
        }
    }
    pub fn BaseUrl(&self) -> &Url {
        &self.base
    }
    pub fn BedrockRegion(&self) -> Option<&str> {
        match &self.routing {
            Routing::Bedrock { region, .. } => Some(region),
            _ => None,
        }
    }
    pub fn BedrockEndpoint(&self) -> Option<BedrockEndpoint> {
        match self.routing {
            Routing::Bedrock { endpoint, .. } => Some(endpoint),
            _ => None,
        }
    }
    pub(crate) fn NeedsModel(&self, path: &str) -> bool {
        matches!(
            &self.routing,
            Routing::Azure {
                deployment: None,
                ..
            }
        ) && DeploymentEndpoint(path)
    }
    pub(crate) fn Route(
        &self,
        path: &str,
        query: &[(&str, &str)],
        model: Option<&str>,
    ) -> Result<(Url, Vec<(String, String)>), Error> {
        let mut query = query
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<Vec<_>>();
        let mut base = self.base.clone();
        if let Routing::Azure {
            root,
            deployment,
            apiVersion,
        } = &self.routing
        {
            if DeploymentEndpoint(path) {
                if deployment.is_none()
                    && let Some(model) = model
                {
                    base = DeploymentBase(root, model)?;
                }
            } else {
                base = root.clone();
            }
            let versions = query
                .iter()
                .filter(|(k, _)| k == "api-version")
                .collect::<Vec<_>>();
            match versions.as_slice() {
                [] => query.push(("api-version".into(), apiVersion.clone())),
                [(_, value)] => ApiVersion(value)?,
                _ => return Err(Invalid()),
            }
        }
        if base.origin() != self.base.origin() {
            return Err(Error::InvalidRequest(
                "Provider route crossed configured origin".into(),
            ));
        }
        Ok((base, query))
    }
    /// Same-origin Azure Realtime plan uses explicit configured API-version
    /// and fixed or model-derived deployment query, never an auth query.
    pub(crate) fn AzureSocketRoute(
        &self,
        model: &str,
        mut query: Vec<(String, String)>,
    ) -> Result<(Url, Vec<(String, String)>), Error> {
        let Routing::Azure {
            root,
            deployment,
            apiVersion,
        } = &self.routing
        else {
            return Err(Invalid());
        };
        if model.trim().is_empty() {
            return Err(Error::InvalidRequest(
                "Model is required for Azure Realtime".into(),
            ));
        }
        let selected = deployment.as_deref().unwrap_or(model);
        EncodeSegment(selected)?;
        query.retain(|(k, _)| !matches!(k.as_str(), "api-version" | "deployment" | "model"));
        query.push(("api-version".into(), apiVersion.clone()));
        query.push(("deployment".into(), selected.to_owned()));
        Ok((root.clone(), query))
    }
    pub(crate) fn NeedsSigning(&self) -> bool {
        self.credential.kind == ProviderAuthKind::AwsSigV4
    }
    pub(crate) async fn SignRequest(&self, request: &mut reqwest::Request) -> Result<(), Error> {
        if request.url().origin() != self.base.origin() {
            return Err(Error::InvalidRequest(
                "Provider credential refused outside configured origin".into(),
            ));
        }
        let Routing::Bedrock { endpoint, region } = &self.routing else {
            return Err(Invalid());
        };
        NormalizeSigningQuery(request.url_mut());
        let body = match request.body() {
            None => &[][..],
            Some(body) => body.as_bytes().ok_or_else(|| {
                Error::InvalidRequest("AWS SigV4 requires a replayable body".into())
            })?,
        };
        let service = match endpoint {
            BedrockEndpoint::Mantle => SigningService::BedrockMantle,
            BedrockEndpoint::Runtime => SigningService::BedrockRuntime,
        };
        let credential = self.credential.ResolveAws().await?;
        let date = SigningDate::Now()?;
        let signed = SignAt(
            &credential,
            region,
            service,
            &date,
            SigningRequest {
                method: request.method(),
                url: request.url(),
                headers: request.headers(),
                body,
            },
        )?;
        request.headers_mut().extend(signed.Headers().clone());
        Ok(())
    }
    pub(crate) async fn Headers(&self, url: &Url) -> Result<HeaderMap, Error> {
        if url.origin() != self.base.origin() {
            return Err(Error::InvalidRequest(
                "Provider credential refused outside configured origin".into(),
            ));
        }
        self.credential.Headers().await
    }
}
