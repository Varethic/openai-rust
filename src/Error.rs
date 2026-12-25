use reqwest::{StatusCode, header::HeaderMap};
use serde::Deserialize;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportKind {
    Connection,
    Timeout,
    Body,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiErrorKind {
    BadRequest,
    Authentication,
    Permission,
    NotFound,
    Conflict,
    Unprocessable,
    RateLimit,
    Server,
    Redirect,
    Other,
}

#[derive(Clone, Deserialize)]
pub struct ApiErrorBody {
    pub message: Option<String>,
    #[serde(rename = "type")]
    pub errorType: Option<String>,
    pub code: Option<serde_json::Value>,
    pub param: Option<serde_json::Value>,
}

/// Whether the original error body's complete decoded bytes were retained.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorBodyRetention {
    Complete,
    Omitted,
    TooLarge,
    Deadline,
    Incomplete,
}
#[derive(Clone)]
pub struct ApiError {
    pub status: StatusCode,
    pub requestId: Option<String>,
    pub details: Option<ApiErrorBody>,
    body: Vec<u8>,
    headers: HeaderMap,
    retention: ErrorBodyRetention,
}

impl ApiError {
    pub(crate) fn New(status: StatusCode, requestId: Option<String>, body: Vec<u8>) -> Self {
        #[derive(Deserialize)]
        struct Envelope {
            error: ApiErrorBody,
        }
        let details = serde_json::from_slice::<Envelope>(&body)
            .ok()
            .map(|x| x.error);
        Self {
            status,
            requestId,
            details,
            body,
            headers: HeaderMap::new(),
            retention: ErrorBodyRetention::Complete,
        }
    }

    pub(crate) fn WithHeaders(mut self, headers: HeaderMap) -> Self {
        self.headers = headers;
        self
    }

    // Explicit caller access only; Debug and Display never expose headers.
    pub fn Headers(&self) -> &HeaderMap {
        &self.headers
    }

    pub fn Body(&self) -> &[u8] {
        &self.body
    }
    pub fn BodyRetention(&self) -> ErrorBodyRetention {
        self.retention
    }
    pub(crate) fn WithRetention(mut self, retention: ErrorBodyRetention) -> Self {
        self.retention = retention;
        self
    }

    // Normalized diagnostic string, preserving the original code in details and Body().
    pub fn Code(&self) -> Option<String> {
        match self.details.as_ref()?.code.as_ref()? {
            serde_json::Value::Null => None,
            serde_json::Value::String(code) => Some(code.clone()),
            serde_json::Value::Bool(code) => Some((if *code { "True" } else { "False" }).into()),
            other => Some(other.to_string()),
        }
    }

    pub fn Kind(&self) -> ApiErrorKind {
        match self.status.as_u16() {
            400 => ApiErrorKind::BadRequest,
            401 => ApiErrorKind::Authentication,
            403 => ApiErrorKind::Permission,
            404 => ApiErrorKind::NotFound,
            409 => ApiErrorKind::Conflict,
            422 => ApiErrorKind::Unprocessable,
            429 => ApiErrorKind::RateLimit,
            500..=599 => ApiErrorKind::Server,
            300..=399 => ApiErrorKind::Redirect,
            _ => ApiErrorKind::Other,
        }
    }
}

impl fmt::Debug for ApiError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("ApiError")
            .field("status", &self.status)
            .field("kind", &self.Kind())
            .field("bodyBytes", &self.body.len())
            .field("bodyRetention", &self.retention)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatFinishReason {
    Length,
    ContentFilter,
}
pub struct ChatFinishFailure {
    pub reason: ChatFinishReason,
    snapshot: serde_json::Value,
}
impl ChatFinishFailure {
    pub(crate) fn New(reason: ChatFinishReason, snapshot: serde_json::Value) -> Self {
        Self { reason, snapshot }
    }
    /// Explicit opt-in access to the provider completion or partial stream snapshot.
    pub fn Snapshot(&self) -> &serde_json::Value {
        &self.snapshot
    }
}
impl fmt::Debug for ChatFinishFailure {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("ChatFinishFailure")
            .field("reason", &self.reason)
            .finish_non_exhaustive()
    }
}

#[derive(Debug)]
pub enum Error {
    Cancelled,
    InvalidRequest(String),
    InvalidResponse(&'static str),
    ChatFinish(Box<ChatFinishFailure>),
    Transport(TransportKind),
    Api(Box<ApiError>),
    Json {
        category: serde_json::error::Category,
        line: usize,
        column: usize,
        requestId: Option<String>,
    },
    ResponseTooLarge {
        limit: usize,
        status: StatusCode,
    },
    StreamProtocol(&'static str),
    Pagination(&'static str),
}

impl Error {
    pub(crate) fn FromTransport(error: reqwest::Error) -> Self {
        if error.is_timeout() {
            Self::Transport(TransportKind::Timeout)
        } else if error.is_connect() {
            Self::Transport(TransportKind::Connection)
        } else if error.is_body() || error.is_decode() {
            Self::Transport(TransportKind::Body)
        } else {
            Self::Transport(TransportKind::Other)
        }
    }

    pub(crate) fn FromJson(error: serde_json::Error, requestId: Option<String>) -> Self {
        Self::Json {
            category: error.classify(),
            line: error.line(),
            column: error.column(),
            requestId,
        }
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::FromJson(error, None)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled => out.write_str("SDK request cancelled"),
            Self::InvalidRequest(message) => write!(out, "{message}"),
            Self::InvalidResponse(message) => write!(out, "Invalid API response: {message}"),
            Self::ChatFinish(failure) => write!(
                out,
                "Structured chat ended without a parseable completion: {:?}",
                failure.reason
            ),
            Self::Transport(kind) => write!(out, "HTTP transport failed: {kind:?}"),
            Self::Api(error) => write!(
                out,
                "API request failed: {} {:?}",
                error.status.as_u16(),
                error.Kind()
            ),
            Self::Json {
                category,
                line,
                column,
                ..
            } => write!(out, "JSON {category:?} error at {line}:{column}"),
            Self::ResponseTooLarge { limit, status } => write!(
                out,
                "HTTP {} exceeded the {limit}-byte response limit",
                status.as_u16()
            ),
            Self::StreamProtocol(message) => write!(out, "SSE protocol error: {message}"),
            Self::Pagination(message) => write!(out, "Pagination error: {message}"),
        }
    }
}

impl std::error::Error for Error {}
