//! Bounded origin-scoped async WebSocket transport through the authenticated
//! native Rust client. No automatic replay, redirect, or credential discovery.
use crate::ClientModule::{BuildUrl, RequestId};
use crate::ConfigModule::CheckedHeader;
use crate::{ApiError, Client, EncodeSegment, Error, TransportKind};
use futures_util::{SinkExt, StreamExt};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use serde::{Serialize, de::DeserializeOwned};
use std::{fmt, time::Duration};
use tokio::net::TcpStream;
use tokio_tungstenite::{
    Connector, MaybeTlsStream, WebSocketStream, connect_async_tls_with_config,
    tungstenite::{self, Message, client::IntoClientRequest, protocol::WebSocketConfig},
};

#[derive(Clone)]
pub enum SocketTarget {
    Responses,
    BetaResponses,
    Realtime {
        model: Option<String>,
        callId: Option<String>,
    },
    BetaRealtime {
        model: String,
    },
    RealtimeTranslations {
        model: String,
    },
    Live,
    LiveSideband {
        sessionId: String,
        gracefulClose: Option<bool>,
    },
    LiveFork {
        sessionId: String,
    },
}
impl fmt::Debug for SocketTarget {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("SocketTarget { .. }")
    }
}
#[derive(Clone, Default)]
pub struct SocketOptions {
    query: Vec<(String, String)>,
    headers: HeaderMap,
    timeout: Option<Duration>,
    messageBytes: Option<usize>,
    trustedRoots: Option<rustls::RootCertStore>,
}
impl fmt::Debug for SocketOptions {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("SocketOptions")
            .field("queryCount", &self.query.len())
            .field("headerCount", &self.headers.len())
            .field("timeout", &self.timeout)
            .field("messageBytes", &self.messageBytes)
            .field("hasExplicitTrustRoots", &self.trustedRoots.is_some())
            .finish()
    }
}
impl SocketOptions {
    pub fn New() -> Self {
        Self::default()
    }
    pub fn WithQuery(mut self, name: &str, value: &str) -> Result<Self, Error> {
        if name.is_empty()
            || name.len() > 512
            || value.len() > 8192
            || self.query.len() >= 64
            || name.chars().any(char::is_control)
            || value.chars().any(char::is_control)
            || matches!(
                name.to_ascii_lowercase().as_str(),
                "authorization"
                    | "api-key"
                    | "token"
                    | "access_token"
                    | "api_key"
                    | "model"
                    | "call_id"
                    | "deployment"
                    | "api-version"
                    | "graceful_close"
            )
        {
            return Err(Error::InvalidRequest(
                "Invalid or reserved socket query parameter".into(),
            ));
        }
        self.query.push((name.into(), value.into()));
        Ok(self)
    }
    pub fn WithHeader(mut self, name: &str, value: &str) -> Result<Self, Error> {
        let name = HeaderName::from_bytes(name.as_bytes())
            .map_err(|_| Error::InvalidRequest("Invalid socket header name".into()))?;
        if self.headers.len() >= 32
            || name.as_str().starts_with("sec-websocket-")
            || name.as_str().starts_with("x-stainless-")
            || name.as_str().starts_with("x-amz-")
            || matches!(
                name.as_str(),
                "host"
                    | "authorization"
                    | "proxy-authorization"
                    | "api-key"
                    | "cookie"
                    | "set-cookie"
                    | "connection"
                    | "upgrade"
                    | "content-length"
                    | "transfer-encoding"
                    | "content-type"
                    | "user-agent"
                    | "openai-beta"
                    | "openai-organization"
                    | "openai-project"
                    | "origin"
            )
        {
            return Err(Error::InvalidRequest("Reserved socket header".into()));
        }
        let mut value = CheckedHeader(value, "socket header value")?;
        value.set_sensitive(true);
        self.headers.insert(name, value);
        Ok(self)
    }
    pub fn WithTimeout(mut self, value: Duration) -> Result<Self, Error> {
        if value.is_zero() || value > Duration::from_secs(86400) {
            return Err(Error::InvalidRequest("Invalid socket timeout".into()));
        }
        self.timeout = Some(value);
        Ok(self)
    }
    // An explicit per-socket trust store replaces system roots, never hostname validation.
    pub fn WithTrustedRootDer(mut self, certificate: &[u8]) -> Result<Self, Error> {
        if certificate.is_empty() || certificate.len() > 65_536 {
            return Err(Error::InvalidRequest(
                "Invalid socket trust root length".into(),
            ));
        }
        let store = self
            .trustedRoots
            .get_or_insert_with(rustls::RootCertStore::empty);
        if store.len() >= 16 {
            return Err(Error::InvalidRequest(
                "Socket trust root limit exceeded".into(),
            ));
        }
        store
            .add(rustls::pki_types::CertificateDer::from(
                certificate.to_vec(),
            ))
            .map_err(|_| Error::InvalidRequest("Invalid socket trust root certificate".into()))?;
        Ok(self)
    }
    pub fn WithMessageLimit(mut self, value: usize) -> Result<Self, Error> {
        if value == 0 || value > 32 * 1024 * 1024 {
            return Err(Error::InvalidRequest("Invalid socket message limit".into()));
        }
        self.messageBytes = Some(value);
        Ok(self)
    }
}
struct RouteInfo {
    path: String,
    query: Vec<(String, String)>,
    betaRealtime: bool,
    realtimeModel: Option<String>,
}
fn Nonempty(value: String) -> Result<String, Error> {
    if value.trim().is_empty() || value.len() > 8192 || value.chars().any(char::is_control) {
        Err(Error::InvalidRequest(
            "Invalid socket route argument".into(),
        ))
    } else {
        Ok(value)
    }
}
impl SocketTarget {
    fn Route(self) -> Result<RouteInfo, Error> {
        let mut query = vec![];
        let mut betaRealtime = false;
        let mut realtimeModel = None;
        let path = match self {
            Self::Responses | Self::BetaResponses => "responses".into(),
            Self::Realtime { model, callId } => {
                if let Some(value) = model {
                    let value = Nonempty(value)?;
                    realtimeModel = Some(value.clone());
                    query.push(("model".into(), value));
                }
                if let Some(value) = callId {
                    query.push(("call_id".into(), Nonempty(value)?));
                }
                "realtime".into()
            }
            Self::BetaRealtime { model } => {
                let model = Nonempty(model)?;
                realtimeModel = Some(model.clone());
                query.push(("model".into(), model));
                betaRealtime = true;
                "realtime".into()
            }
            Self::RealtimeTranslations { model } => {
                query.push(("model".into(), Nonempty(model)?));
                "realtime/translations".into()
            }
            Self::Live => "live/sessions".into(),
            Self::LiveSideband {
                sessionId,
                gracefulClose,
            } => {
                if let Some(close) = gracefulClose {
                    query.push(("graceful_close".into(), close.to_string()));
                }
                format!("live/sessions/{}/attach", EncodeSegment(&sessionId)?)
            }
            Self::LiveFork { sessionId } => {
                format!("live/sessions/{}/fork", EncodeSegment(&sessionId)?)
            }
        };
        Ok(RouteInfo {
            path,
            query,
            betaRealtime,
            realtimeModel,
        })
    }
}
fn SocketError(error: tungstenite::Error, limit: usize) -> Error {
    match error {
        tungstenite::Error::Http(response) => {
            let status = response.status();
            let requestId = RequestId(response.headers());
            let body = response.body().as_deref().unwrap_or_default();
            if body.len() > limit {
                Error::ResponseTooLarge { status, limit }
            } else {
                Error::Api(Box::new(ApiError::New(status, requestId, body.to_vec())))
            }
        }
        tungstenite::Error::Io(_) | tungstenite::Error::Tls(_) => {
            Error::Transport(TransportKind::Connection)
        }
        tungstenite::Error::Capacity(_) => {
            Error::StreamProtocol("Socket message or frame limit exceeded")
        }
        _ => Error::StreamProtocol("Socket handshake or protocol failure"),
    }
}
#[derive(Clone, PartialEq)]
pub enum SocketMessage {
    Text(String),
    Binary(Vec<u8>),
    Close { code: Option<u16>, reason: String },
}
impl fmt::Debug for SocketMessage {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (kind, bytes) = match self {
            Self::Text(v) => ("text", v.len()),
            Self::Binary(v) => ("binary", v.len()),
            Self::Close { reason, .. } => ("close", reason.len()),
        };
        out.debug_struct("SocketMessage")
            .field("kind", &kind)
            .field("bytes", &bytes)
            .finish()
    }
}
pub struct SocketConnection {
    stream: Option<WebSocketStream<MaybeTlsStream<TcpStream>>>,
    timeout: Duration,
    maxBytes: usize,
    requestId: Option<String>,
}
impl fmt::Debug for SocketConnection {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("SocketConnection")
            .field("closed", &self.IsClosed())
            .field("maxBytes", &self.maxBytes)
            .finish_non_exhaustive()
    }
}
impl Client {
    pub async fn ConnectSocket(
        &self,
        target: SocketTarget,
        options: SocketOptions,
    ) -> Result<SocketConnection, Error> {
        let config = self.SocketConfiguration();
        let timeout = options.timeout.unwrap_or(config.timeout);
        let maxBytes = options.messageBytes.unwrap_or(config.maxStreamEventBytes);
        let deadline = tokio::time::Instant::now() + timeout;
        let info = target.Route()?;
        let mut query = info.query;
        query.extend(options.query);
        let base = if let Some(provider) = &config.provider {
            if provider.NeedsSigning() {
                return Err(Error::InvalidRequest(
                    "AWS SigV4 websocket signing is not implemented".into(),
                ));
            }
            if provider.Name() == "azure" {
                if info.path != "realtime" {
                    return Err(Error::InvalidRequest(
                        "Azure socket mode currently supports realtime only".into(),
                    ));
                }
                let model = info.realtimeModel.as_deref().ok_or_else(|| {
                    Error::InvalidRequest("Model is required for Azure Realtime".into())
                })?;
                query.retain(|(k, _)| k != "model");
                let (base, azureQuery) = provider.AzureSocketRoute(model, query)?;
                query = azureQuery;
                base
            } else {
                config.baseUrl.clone()
            }
        } else {
            config.baseUrl.clone()
        };
        let pairs = query
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect::<Vec<_>>();
        let mut url = BuildUrl(&base, &info.path, &pairs)?;
        let connector = if let Some(roots) = options.trustedRoots {
            if url.scheme() != "https" {
                return Err(Error::InvalidRequest(
                    "Explicit socket trust requires WSS".into(),
                ));
            }
            let secure = rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(
                rustls::crypto::aws_lc_rs::default_provider(),
            ))
            .with_safe_default_protocol_versions()
            .map_err(|_| Error::InvalidRequest("Socket TLS configuration failed".into()))?
            .with_root_certificates(roots)
            .with_no_client_auth();
            Some(Connector::Rustls(std::sync::Arc::new(secure)))
        } else {
            None
        };
        let mut headers = if let Some(provider) = &config.provider {
            tokio::time::timeout_at(deadline, provider.Headers(&url))
                .await
                .map_err(|_| Error::Transport(TransportKind::Timeout))??
        } else {
            let key = config
                .apiKey
                .as_ref()
                .ok_or_else(|| Error::InvalidRequest("API key required for socket".into()))?;
            let mut bytes = b"Bearer ".to_vec();
            bytes.extend_from_slice(key.as_bytes());
            let mut value = HeaderValue::from_bytes(&bytes)
                .map_err(|_| Error::InvalidRequest("Invalid authorization".into()))?;
            value.set_sensitive(true);
            let mut headers = HeaderMap::new();
            headers.insert("authorization", value);
            headers
        };
        headers.extend(options.headers);
        if info.betaRealtime {
            headers.insert("openai-beta", HeaderValue::from_static("realtime=v1"));
        }
        if let Some(v) = &config.organization {
            headers.insert("openai-organization", v.clone());
        }
        if let Some(v) = &config.project {
            headers.insert("openai-project", v.clone());
        }
        headers.insert(
            "user-agent",
            HeaderValue::from_static(concat!("openai-rust/", env!("CARGO_PKG_VERSION"))),
        );
        headers.insert("x-stainless-lang", HeaderValue::from_static("rust"));
        headers.insert(
            "x-stainless-package-version",
            HeaderValue::from_static(env!("CARGO_PKG_VERSION")),
        );
        let scheme = if url.scheme() == "https" { "wss" } else { "ws" };
        url.set_scheme(scheme)
            .map_err(|_| Error::InvalidRequest("Invalid socket scheme".into()))?;
        let mut request = url
            .as_str()
            .into_client_request()
            .map_err(|_| Error::InvalidRequest("Invalid socket request".into()))?;
        request.headers_mut().extend(headers);
        let wsConfig = WebSocketConfig::default()
            .max_frame_size(Some(maxBytes))
            .max_message_size(Some(maxBytes))
            .write_buffer_size(0)
            .max_write_buffer_size(maxBytes.saturating_add(64 * 1024));
        let (stream, response) = tokio::time::timeout_at(
            deadline,
            connect_async_tls_with_config(request, Some(wsConfig), false, connector),
        )
        .await
        .map_err(|_| Error::Transport(TransportKind::Timeout))?
        .map_err(|e| SocketError(e, maxBytes))?;
        Ok(SocketConnection {
            stream: Some(stream),
            timeout,
            maxBytes,
            requestId: RequestId(response.headers()),
        })
    }
}
impl SocketConnection {
    pub fn IsClosed(&self) -> bool {
        self.stream.is_none()
    }
    pub fn RequestId(&self) -> Option<&str> {
        self.requestId.as_deref()
    }
    async fn Send(&mut self, message: Message, size: usize) -> Result<(), Error> {
        if size > self.maxBytes {
            return Err(Error::InvalidRequest(
                "Socket message byte limit exceeded".into(),
            ));
        }
        let stream = self
            .stream
            .as_mut()
            .ok_or(Error::StreamProtocol("Socket is closed"))?;
        let result = tokio::time::timeout(self.timeout, stream.send(message)).await;
        match result {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => {
                self.stream.take();
                Err(SocketError(e, self.maxBytes))
            }
            Err(_) => {
                self.stream.take();
                Err(Error::Transport(TransportKind::Timeout))
            }
        }
    }
    pub async fn SendJson<T: Serialize>(&mut self, value: &T) -> Result<(), Error> {
        struct Bound {
            bytes: Vec<u8>,
            limit: usize,
            overflow: bool,
        }
        impl std::io::Write for Bound {
            fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
                if self
                    .bytes
                    .len()
                    .checked_add(data.len())
                    .is_none_or(|n| n > self.limit)
                {
                    self.overflow = true;
                    return Err(std::io::Error::other("socket message limit"));
                }
                self.bytes.extend_from_slice(data);
                Ok(data.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let mut out = Bound {
            bytes: Vec::new(),
            limit: self.maxBytes,
            overflow: false,
        };
        let result = serde_json::to_writer(&mut out, value);
        if out.overflow {
            return Err(Error::InvalidRequest(
                "Socket message byte limit exceeded".into(),
            ));
        }
        result?;
        let text = String::from_utf8(out.bytes)
            .map_err(|_| Error::InvalidRequest("Invalid socket JSON encoding".into()))?;
        let size = text.len();
        self.Send(Message::Text(text.into()), size).await
    }
    pub async fn SendBinary(&mut self, value: Vec<u8>) -> Result<(), Error> {
        let size = value.len();
        self.Send(Message::Binary(value.into()), size).await
    }
    pub async fn Next(&mut self) -> Result<Option<SocketMessage>, Error> {
        let deadline = tokio::time::Instant::now() + self.timeout;
        for _ in 0..128 {
            let Some(stream) = self.stream.as_mut() else {
                return Ok(None);
            };
            let result = tokio::time::timeout_at(deadline, stream.next()).await;
            let message = match result {
                Ok(Some(Ok(v))) => v,
                Ok(Some(Err(e))) => {
                    self.stream.take();
                    return Err(SocketError(e, self.maxBytes));
                }
                Ok(None) => {
                    self.stream.take();
                    return Ok(None);
                }
                Err(_) => {
                    self.stream.take();
                    return Err(Error::Transport(TransportKind::Timeout));
                }
            };
            match message {
                Message::Text(v) => return Ok(Some(SocketMessage::Text(v.to_string()))),
                Message::Binary(v) => return Ok(Some(SocketMessage::Binary(v.to_vec()))),
                Message::Close(frame) => {
                    let (code, reason) = frame.map_or((None, String::new()), |frame| {
                        (Some(frame.code.into()), frame.reason.to_string())
                    });
                    let _ = tokio::time::timeout_at(deadline, stream.flush()).await;
                    self.stream.take();
                    return Ok(Some(SocketMessage::Close { code, reason }));
                }
                Message::Ping(_) => match tokio::time::timeout_at(deadline, stream.flush()).await {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => {
                        self.stream.take();
                        return Err(SocketError(e, self.maxBytes));
                    }
                    Err(_) => {
                        self.stream.take();
                        return Err(Error::Transport(TransportKind::Timeout));
                    }
                },
                Message::Pong(_) | Message::Frame(_) => {}
            }
        }
        self.stream.take();
        Err(Error::StreamProtocol("Socket control frame limit exceeded"))
    }
    pub async fn NextJson<T: DeserializeOwned>(&mut self) -> Result<Option<T>, Error> {
        match self.Next().await? {
            None | Some(SocketMessage::Close { .. }) => Ok(None),
            Some(SocketMessage::Text(v)) => serde_json::from_str(&v)
                .map(Some)
                .map_err(|e| Error::FromJson(e, self.requestId.clone())),
            Some(SocketMessage::Binary(_)) => {
                Err(Error::StreamProtocol("Expected JSON text socket message"))
            }
        }
    }
    pub async fn Close(mut self) -> Result<(), Error> {
        if let Some(mut stream) = self.stream.take() {
            tokio::time::timeout(self.timeout, stream.close(None))
                .await
                .map_err(|_| Error::Transport(TransportKind::Timeout))?
                .map_err(|e| SocketError(e, self.maxBytes))?;
        }
        Ok(())
    }
}
