use crate::Error;
use reqwest::{Url, header::HeaderValue};
use std::{fmt, time::Duration};

#[derive(Clone)]
pub struct Config {
    pub(crate) apiKey: Option<HeaderValue>,
    pub(crate) adminKey: Option<HeaderValue>,
    pub(crate) provider: Option<crate::Providers::ProviderConfig>,
    pub(crate) webhookVerifier: Option<std::sync::Arc<crate::Webhook::WebhookVerifier>>,
    pub(crate) baseUrl: Url,
    pub(crate) organization: Option<HeaderValue>,
    pub(crate) project: Option<HeaderValue>,
    pub(crate) timeout: Duration,
    pub(crate) maxRetries: u32,
    pub(crate) maxResponseBytes: usize,
    pub(crate) maxStreamEventBytes: usize,
    pub(crate) maxUploadBytes: usize,
    pub(crate) maxDownloadBytes: usize,
}

impl fmt::Debug for Config {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("Config")
            .field("apiKey", &"[redacted]")
            .field("adminKey", &"[redacted]")
            .field(
                "provider",
                &self
                    .provider
                    .as_ref()
                    .map(crate::Providers::ProviderConfig::Name),
            )
            .field("hasWebhookVerifier", &self.webhookVerifier.is_some())
            .field("baseUrl", &self.baseUrl.origin().ascii_serialization())
            .field("timeout", &self.timeout)
            .field("maxRetries", &self.maxRetries)
            .field("maxResponseBytes", &self.maxResponseBytes)
            .field("maxStreamEventBytes", &self.maxStreamEventBytes)
            .field("maxUploadBytes", &self.maxUploadBytes)
            .field("maxDownloadBytes", &self.maxDownloadBytes)
            .finish_non_exhaustive()
    }
}

pub(crate) fn CheckedHeader(value: &str, label: &str) -> Result<HeaderValue, Error> {
    if value.is_empty()
        || value.trim() != value
        || value.len() > 8192
        || value.bytes().any(|b| b.is_ascii_control())
    {
        return Err(Error::InvalidRequest(format!("Invalid {label}")));
    }
    HeaderValue::from_str(value).map_err(|_| Error::InvalidRequest(format!("Invalid {label}")))
}

pub(crate) fn ParseBaseUrl(value: &str) -> Result<Url, Error> {
    if value.trim() != value
        || value.is_empty()
        || value.contains('\\')
        || value.bytes().any(|byte| byte.is_ascii_control())
    {
        return Err(Error::InvalidRequest("Invalid base URL".into()));
    }
    let normalized = if value.ends_with('/') {
        value.to_owned()
    } else {
        format!("{value}/")
    };
    let url =
        Url::parse(&normalized).map_err(|_| Error::InvalidRequest("Invalid base URL".into()))?;
    let loopback = url.host_str().is_some_and(|host| {
        host.eq_ignore_ascii_case("localhost")
            || host
                .trim_matches(['[', ']'])
                .parse::<std::net::IpAddr>()
                .is_ok_and(|ip| ip.is_loopback())
    });
    if !url.has_host()
        || !(url.scheme() == "https" || (url.scheme() == "http" && loopback))
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(Error::InvalidRequest("Base URL must use HTTPS (HTTP only for literal loopback) without credentials, query or fragment".into()));
    }
    Ok(url)
}

fn Credential(key: &str, label: &str) -> Result<HeaderValue, Error> {
    let mut header = CheckedHeader(key, label)?;
    if key
        .bytes()
        .any(|b| b.is_ascii_whitespace() || !b.is_ascii())
    {
        return Err(Error::InvalidRequest(format!("Invalid {label}")));
    }
    header.set_sensitive(true);
    Ok(header)
}

impl Config {
    pub fn New(apiKey: impl Into<String>) -> Result<Self, Error> {
        Self::WithCredentials(Some(Credential(&apiKey.into(), "API key")?), None)
    }

    /// Explicitly construct an administration-only client configuration.
    /// The admin credential cannot be used by normal resource requests.
    pub fn AdminOnly(adminKey: &str) -> Result<Self, Error> {
        Self::WithCredentials(None, Some(Credential(adminKey, "admin API key")?))
    }

    pub fn WithAdminKey(mut self, adminKey: &str) -> Result<Self, Error> {
        if self.provider.is_some() {
            return Err(Error::InvalidRequest(
                "Provider credentials cannot authorize admin requests".into(),
            ));
        }
        self.adminKey = Some(Credential(adminKey, "admin API key")?);
        Ok(self)
    }

    pub fn WithWebhookSecret(mut self, secret: &str) -> Result<Self, Error> {
        let verifier = crate::Webhook::WebhookVerifier::New(secret)
            .map_err(|_| Error::InvalidRequest("Invalid webhook secret".into()))?;
        self.webhookVerifier = Some(std::sync::Arc::new(verifier));
        Ok(self)
    }

    fn WithCredentials(
        apiKey: Option<HeaderValue>,
        adminKey: Option<HeaderValue>,
    ) -> Result<Self, Error> {
        if apiKey.is_none() && adminKey.is_none() {
            return Err(Error::InvalidRequest(
                "API key or admin API key required".into(),
            ));
        }
        Self::Defaults(apiKey, adminKey)
    }

    pub fn ForProvider(provider: crate::Providers::ProviderConfig) -> Result<Self, Error> {
        let mut config = Self::Defaults(None, None)?;
        config.baseUrl = provider.BaseUrl().clone();
        config.provider = Some(provider);
        Ok(config)
    }

    fn Defaults(apiKey: Option<HeaderValue>, adminKey: Option<HeaderValue>) -> Result<Self, Error> {
        Ok(Self {
            apiKey,
            adminKey,
            provider: None,
            webhookVerifier: None,
            baseUrl: ParseBaseUrl("https://api.openai.com/v1")?,
            organization: None,
            project: None,
            timeout: Duration::from_secs(600),
            maxRetries: 2,
            maxResponseBytes: 32 * 1024 * 1024,
            maxStreamEventBytes: 4 * 1024 * 1024,
            maxUploadBytes: 80 * 1024 * 1024,
            maxDownloadBytes: 512 * 1024 * 1024,
        })
    }

    // Environment lookup is explicit; it never opens a dotenv file.
    pub fn FromEnvironment() -> Result<Self, Error> {
        fn OptionalCredential(name: &str) -> Result<Option<HeaderValue>, Error> {
            match std::env::var(name) {
                Ok(value) => Credential(&value, name).map(Some),
                Err(std::env::VarError::NotPresent) => Ok(None),
                Err(std::env::VarError::NotUnicode(_)) => {
                    Err(Error::InvalidRequest(format!("Invalid {name}")))
                }
            }
        }
        let mut config = Self::WithCredentials(
            OptionalCredential("OPENAI_API_KEY")?,
            OptionalCredential("OPENAI_ADMIN_KEY")?,
        )?;
        for (name, apply) in [
            (
                "OPENAI_BASE_URL",
                Self::WithBaseUrl as fn(Self, &str) -> Result<Self, Error>,
            ),
            ("OPENAI_ORG_ID", Self::WithOrganization),
            ("OPENAI_PROJECT_ID", Self::WithProject),
            ("OPENAI_WEBHOOK_SECRET", Self::WithWebhookSecret),
        ] {
            match std::env::var(name) {
                Ok(value) => config = apply(config, &value)?,
                Err(std::env::VarError::NotPresent) => (),
                Err(std::env::VarError::NotUnicode(_)) => {
                    return Err(Error::InvalidRequest(format!("Invalid {name}")));
                }
            }
        }
        Ok(config)
    }

    pub fn WithBaseUrl(mut self, url: &str) -> Result<Self, Error> {
        if self.provider.is_some() {
            return Err(Error::InvalidRequest(
                "Reconstruct provider configuration to change its endpoint".into(),
            ));
        }
        self.baseUrl = ParseBaseUrl(url)?;
        Ok(self)
    }

    pub fn WithOrganization(mut self, value: &str) -> Result<Self, Error> {
        if self.provider.as_ref().is_some_and(|p| p.Name() == "vertex") {
            return Err(Error::InvalidRequest(
                "Vertex owns authentication; remove OpenAI organization".into(),
            ));
        }
        self.organization = Some(CheckedHeader(value, "organization")?);
        Ok(self)
    }

    pub fn WithProject(mut self, value: &str) -> Result<Self, Error> {
        if self.provider.as_ref().is_some_and(|p| p.Name() == "vertex") {
            return Err(Error::InvalidRequest(
                "Vertex owns authentication; remove OpenAI project".into(),
            ));
        }
        self.project = Some(CheckedHeader(value, "project")?);
        Ok(self)
    }

    pub fn WithTimeout(mut self, timeout: Duration) -> Result<Self, Error> {
        if timeout.is_zero() || timeout > Duration::from_secs(86400) {
            return Err(Error::InvalidRequest(
                "Timeout must be positive and at most 24 hours".into(),
            ));
        }
        self.timeout = timeout;
        Ok(self)
    }

    pub fn WithMaxRetries(mut self, count: u32) -> Result<Self, Error> {
        if count > 10 {
            return Err(Error::InvalidRequest(
                "Retry count must not exceed 10".into(),
            ));
        }
        self.maxRetries = count;
        Ok(self)
    }

    pub fn WithMaxResponseBytes(mut self, limit: usize) -> Result<Self, Error> {
        if limit == 0 || limit > 128 * 1024 * 1024 {
            return Err(Error::InvalidRequest("Invalid response byte limit".into()));
        }
        self.maxResponseBytes = limit;
        Ok(self)
    }

    pub fn WithMaxStreamEventBytes(mut self, limit: usize) -> Result<Self, Error> {
        if limit == 0 || limit > 32 * 1024 * 1024 {
            return Err(Error::InvalidRequest(
                "Invalid stream event byte limit".into(),
            ));
        }
        self.maxStreamEventBytes = limit;
        Ok(self)
    }

    pub fn WithMaxUploadBytes(mut self, limit: usize) -> Result<Self, Error> {
        if limit == 0 || limit > 128 * 1024 * 1024 {
            return Err(Error::InvalidRequest(
                "Invalid upload payload byte limit".into(),
            ));
        }
        self.maxUploadBytes = limit;
        Ok(self)
    }

    pub fn WithMaxDownloadBytes(mut self, limit: usize) -> Result<Self, Error> {
        if limit == 0 || limit > 2 * 1024 * 1024 * 1024usize {
            return Err(Error::InvalidRequest(
                "Invalid streaming download byte limit".into(),
            ));
        }
        self.maxDownloadBytes = limit;
        Ok(self)
    }

    pub fn BaseUrl(&self) -> &Url {
        &self.baseUrl
    }
}
