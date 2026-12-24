//! Offline webhook authentication. No HTTP request is made by these helpers.
use crate::ExtraResources::GenWebhooksResource;
use crate::WebhookTypes::UnwrapWebhookEvent;
use base64::{Engine, engine::general_purpose::STANDARD};
use ring::hmac;
use serde_json::Value;
use std::{
    fmt,
    time::{SystemTime, UNIX_EPOCH},
};
use subtle::ConstantTimeEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WebhookError {
    MissingSecret,
    InvalidSecret,
    MissingHeader(&'static str),
    DuplicateHeader(&'static str),
    InvalidTimestamp,
    TooOld,
    TooNew,
    InvalidUtf8,
    NonAsciiSignature,
    Mismatch,
    InvalidPayload,
    Limit,
    Clock,
}
impl fmt::Display for WebhookError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingSecret => out.write_str(
                "The webhook secret must either be set in configuration or passed explicitly",
            ),
            Self::InvalidSecret => {
                out.write_str("The webhook secret must not be empty or malformed after decoding")
            }
            Self::MissingHeader(name) => write!(out, "Could not find {name} header"),
            Self::DuplicateHeader(name) => write!(out, "Duplicate {name} header"),
            Self::InvalidTimestamp => out.write_str("Invalid webhook timestamp format"),
            Self::TooOld => out.write_str("Webhook timestamp is too old"),
            Self::TooNew => out.write_str("Webhook timestamp is too new"),
            Self::InvalidUtf8 => out.write_str("Webhook payload is not valid UTF-8"),
            Self::NonAsciiSignature => out.write_str("Webhook signature contains non-ASCII data"),
            Self::Mismatch => {
                out.write_str("The given webhook signature does not match the expected signature")
            }
            Self::InvalidPayload => out.write_str("Invalid verified webhook JSON event"),
            Self::Limit => out.write_str("Webhook header or payload limit exceeded"),
            Self::Clock => out.write_str("Webhook clock is unavailable"),
        }
    }
}
impl std::error::Error for WebhookError {}
pub struct WebhookVerifier {
    key: hmac::Key,
}
impl fmt::Debug for WebhookVerifier {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("WebhookVerifier { key: [redacted] }")
    }
}
fn RequiredHeader<'a>(
    headers: &[(&'a str, &'a str)],
    name: &'static str,
) -> Result<&'a str, WebhookError> {
    let mut values = headers
        .iter()
        .filter(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| *value);
    let value = values.next().ok_or(WebhookError::MissingHeader(name))?;
    if values.next().is_some() {
        return Err(WebhookError::DuplicateHeader(name));
    }
    if value.len() > 16 * 1024 || value.bytes().any(|b| b == 0 || b == b'\r' || b == b'\n') {
        return Err(WebhookError::Limit);
    }
    Ok(value)
}
fn Now() -> Result<i128, WebhookError> {
    Ok(i128::from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| WebhookError::Clock)?
            .as_secs(),
    ))
}
impl WebhookVerifier {
    pub fn New(secret: &str) -> Result<Self, WebhookError> {
        if secret.len() > 16 * 1024 {
            return Err(WebhookError::Limit);
        }
        let bytes = if let Some(encoded) = secret.strip_prefix("whsec_") {
            STANDARD
                .decode(encoded)
                .map_err(|_| WebhookError::InvalidSecret)?
        } else {
            secret.as_bytes().to_vec()
        };
        if bytes.is_empty() {
            return Err(WebhookError::InvalidSecret);
        }
        Ok(Self {
            key: hmac::Key::new(hmac::HMAC_SHA256, &bytes),
        })
    }
    pub fn VerifySignature(
        &self,
        payload: &[u8],
        headers: &[(&str, &str)],
    ) -> Result<(), WebhookError> {
        self.VerifySignatureAt(payload, headers, Now()?, 300)
    }
    pub fn VerifySignatureAt(
        &self,
        payload: &[u8],
        headers: &[(&str, &str)],
        now: i128,
        tolerance: i64,
    ) -> Result<(), WebhookError> {
        if headers.len() > 128 || payload.len() > 128 * 1024 * 1024 {
            return Err(WebhookError::Limit);
        }
        // Keep required-header failure order and original raw timestamp text.
        let signatures = RequiredHeader(headers, "webhook-signature")?;
        let timestamp = RequiredHeader(headers, "webhook-timestamp")?;
        let id = RequiredHeader(headers, "webhook-id")?;
        let seconds = timestamp
            .trim()
            .parse::<i128>()
            .map_err(|_| WebhookError::InvalidTimestamp)?;
        if now.saturating_sub(seconds) > i128::from(tolerance) {
            return Err(WebhookError::TooOld);
        }
        if seconds.saturating_sub(now) > i128::from(tolerance) {
            return Err(WebhookError::TooNew);
        }
        std::str::from_utf8(payload).map_err(|_| WebhookError::InvalidUtf8)?;
        let mut mac = hmac::Context::with_key(&self.key);
        mac.update(id.as_bytes());
        mac.update(b".");
        mac.update(timestamp.as_bytes());
        mac.update(b".");
        for chunk in payload.chunks(64 * 1024) {
            mac.update(chunk);
        }
        let expected = STANDARD.encode(mac.sign().as_ref());
        let mut matched = 0u8;
        let mut count = 0usize;
        for candidate in signatures.split_whitespace() {
            count += 1;
            if count > 128 {
                return Err(WebhookError::Limit);
            }
            let signature = candidate.strip_prefix("v1,").unwrap_or(candidate);
            if !signature.is_ascii() {
                return Err(WebhookError::NonAsciiSignature);
            }
            matched |= expected.as_bytes().ct_eq(signature.as_bytes()).unwrap_u8();
        }
        if matched == 0 {
            return Err(WebhookError::Mismatch);
        }
        Ok(())
    }
    pub fn SignatureMatchesAt(
        &self,
        payload: &[u8],
        headers: &[(&str, &str)],
        now: i128,
        tolerance: i64,
    ) -> Result<bool, WebhookError> {
        match self.VerifySignatureAt(payload, headers, now, tolerance) {
            Ok(()) => Ok(true),
            Err(WebhookError::Mismatch) => Ok(false),
            Err(error) => Err(error),
        }
    }
    pub fn Unwrap(
        &self,
        payload: &[u8],
        headers: &[(&str, &str)],
    ) -> Result<UnwrapWebhookEvent, WebhookError> {
        self.UnwrapAt(payload, headers, Now()?)
    }
    pub fn UnwrapAt(
        &self,
        payload: &[u8],
        headers: &[(&str, &str)],
        now: i128,
    ) -> Result<UnwrapWebhookEvent, WebhookError> {
        self.VerifySignatureAt(payload, headers, now, 300)?;
        serde_json::from_slice(payload).map_err(|_| WebhookError::InvalidPayload)
    }
    pub fn UnwrapRawAt(
        &self,
        payload: &[u8],
        headers: &[(&str, &str)],
        now: i128,
    ) -> Result<Value, WebhookError> {
        self.VerifySignatureAt(payload, headers, now, 300)?;
        serde_json::from_slice(payload).map_err(|_| WebhookError::InvalidPayload)
    }
}
impl GenWebhooksResource<'_> {
    fn Verifier(
        &self,
        secret: Option<&str>,
    ) -> Result<std::sync::Arc<WebhookVerifier>, WebhookError> {
        if let Some(secret) = secret {
            return Ok(std::sync::Arc::new(WebhookVerifier::New(secret)?));
        }
        self.client
            .ConfiguredWebhookVerifier()
            .ok_or(WebhookError::MissingSecret)
    }
    pub fn VerifySignature(
        &self,
        payload: &[u8],
        headers: &[(&str, &str)],
        secret: Option<&str>,
    ) -> Result<(), WebhookError> {
        self.Verifier(secret)?.VerifySignature(payload, headers)
    }
    pub fn VerifySignatureAt(
        &self,
        payload: &[u8],
        headers: &[(&str, &str)],
        secret: Option<&str>,
        now: i128,
        tolerance: i64,
    ) -> Result<(), WebhookError> {
        self.Verifier(secret)?
            .VerifySignatureAt(payload, headers, now, tolerance)
    }
    pub fn Unwrap(
        &self,
        payload: &[u8],
        headers: &[(&str, &str)],
        secret: Option<&str>,
    ) -> Result<UnwrapWebhookEvent, WebhookError> {
        self.Verifier(secret)?.Unwrap(payload, headers)
    }
    pub fn UnwrapAt(
        &self,
        payload: &[u8],
        headers: &[(&str, &str)],
        secret: Option<&str>,
        now: i128,
    ) -> Result<UnwrapWebhookEvent, WebhookError> {
        self.Verifier(secret)?.UnwrapAt(payload, headers, now)
    }
    pub fn UnwrapRawAt(
        &self,
        payload: &[u8],
        headers: &[(&str, &str)],
        secret: Option<&str>,
        now: i128,
    ) -> Result<Value, WebhookError> {
        self.Verifier(secret)?.UnwrapRawAt(payload, headers, now)
    }
}
