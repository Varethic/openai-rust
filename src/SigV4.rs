//! AWS SigV4 protocol using ring's SHA-256/HMAC primitives. Pure explicit
//! signing only; no profile discovery, STS, network or ambient credentials.
use crate::{ConfigModule::CheckedHeader, Error};
use reqwest::{
    Method, Url,
    header::{HeaderMap, HeaderValue},
};
use ring::{digest, hmac};
use std::{collections::BTreeMap, fmt, time::SystemTime};

#[derive(Clone)]
pub struct AwsCredentials {
    accessKeyId: String,
    secret: Vec<u8>,
    token: Option<HeaderValue>,
}
impl fmt::Debug for AwsCredentials {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("AwsCredentials { [redacted] }")
    }
}
impl AwsCredentials {
    pub fn New(accessKeyId: &str, secret: &str, sessionToken: Option<&str>) -> Result<Self, Error> {
        if accessKeyId.is_empty()
            || accessKeyId.len() > 128
            || !accessKeyId.bytes().all(|b| b.is_ascii_alphanumeric())
            || secret.is_empty()
            || secret.len() > 4096
            || secret
                .bytes()
                .any(|b| !b.is_ascii() || b.is_ascii_whitespace() || b.is_ascii_control())
        {
            return Err(Error::InvalidRequest(
                "Invalid AWS signing credential".into(),
            ));
        }
        let token = sessionToken
            .map(|value| {
                let mut h = CheckedHeader(value, "AWS session token")?;
                h.set_sensitive(true);
                Ok::<_, Error>(h)
            })
            .transpose()?;
        Ok(Self {
            accessKeyId: accessKeyId.into(),
            secret: secret.as_bytes().to_vec(),
            token,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SigningService {
    BedrockMantle,
    BedrockRuntime,
}
impl SigningService {
    pub fn Name(self) -> &'static str {
        match self {
            Self::BedrockMantle => "bedrock-mantle",
            Self::BedrockRuntime => "bedrock",
        }
    }
}
#[derive(Clone, PartialEq, Eq)]
pub struct SigningDate(String);
impl fmt::Debug for SigningDate {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_tuple("SigningDate").field(&self.0).finish()
    }
}
impl SigningDate {
    pub fn Parse(value: &str) -> Result<Self, Error> {
        let bytes = value.as_bytes();
        if bytes.len() != 16
            || bytes[8] != b'T'
            || bytes[15] != b'Z'
            || !bytes
                .iter()
                .enumerate()
                .all(|(i, b)| i == 8 || i == 15 || b.is_ascii_digit())
        {
            return Err(Error::InvalidRequest("Invalid AWS signing date".into()));
        }
        let read = |range: std::ops::Range<usize>| value[range].parse::<u32>().unwrap_or(0);
        let year = read(0..4);
        let month = read(4..6);
        let day = read(6..8);
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let maxDay = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => 0,
        };
        if year < 1970
            || day == 0
            || day > maxDay
            || read(9..11) > 23
            || read(11..13) > 59
            || read(13..15) > 59
        {
            return Err(Error::InvalidRequest("Invalid AWS signing date".into()));
        }
        Ok(Self(value.into()))
    }
    pub fn Now() -> Result<Self, Error> {
        let current = SystemTime::now();
        let text = httpdate::fmt_http_date(current);
        if text.len() != 29 {
            return Err(Error::InvalidRequest("Invalid signing clock".into()));
        }
        let month = match &text[8..11] {
            "Jan" => "01",
            "Feb" => "02",
            "Mar" => "03",
            "Apr" => "04",
            "May" => "05",
            "Jun" => "06",
            "Jul" => "07",
            "Aug" => "08",
            "Sep" => "09",
            "Oct" => "10",
            "Nov" => "11",
            "Dec" => "12",
            _ => return Err(Error::InvalidRequest("Invalid signing clock".into())),
        };
        Self::Parse(&format!(
            "{}{month}{}T{}{}{}Z",
            &text[12..16],
            &text[5..7],
            &text[17..19],
            &text[20..22],
            &text[23..25]
        ))
    }
    pub fn AsStr(&self) -> &str {
        &self.0
    }
}
fn Hex(bytes: &[u8]) -> String {
    const H: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(char::from(H[(b >> 4) as usize]));
        out.push(char::from(H[(b & 15) as usize]));
    }
    out
}
fn Hash(bytes: &[u8]) -> String {
    Hex(digest::digest(&digest::SHA256, bytes).as_ref())
}
fn Mac(key: &[u8], data: &[u8]) -> Vec<u8> {
    let key = hmac::Key::new(hmac::HMAC_SHA256, key);
    hmac::sign(&key, data).as_ref().to_vec()
}
fn Encode(value: &str, slash: bool) -> String {
    const H: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::new();
    for b in value.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) || (slash && b == b'/') {
            out.push(char::from(b));
        } else {
            out.push('%');
            out.push(char::from(H[(b >> 4) as usize]));
            out.push(char::from(H[(b & 15) as usize]));
        }
    }
    out
}
fn Region(region: &str) -> bool {
    let pieces = region.split('-').collect::<Vec<_>>();
    pieces.len() >= 3
        && region.len() <= 64
        && (2..=8).contains(&pieces[0].len())
        && pieces[0].bytes().all(|b| b.is_ascii_lowercase())
        && pieces[1..pieces.len() - 1].iter().all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
        && pieces
            .last()
            .is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}
fn Host(url: &Url) -> Result<String, Error> {
    let host = url
        .host_str()
        .ok_or_else(|| Error::InvalidRequest("Missing signing host".into()))?;
    Ok(url
        .port()
        .map_or_else(|| host.to_owned(), |port| format!("{host}:{port}")))
}
fn CanonicalPath(url: &Url) -> String {
    let path = url.path();
    let trailing = path.ends_with('/');
    let mut parts = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    let mut normal = format!("/{}", parts.join("/"));
    if trailing && !normal.ends_with('/') {
        normal.push('/');
    }
    Encode(&normal, true)
}
/// AWS requires percent-encoded spaces, never form-encoded plus. Preserve
/// actual repeated query order while using the same encoded values to sign.
pub(crate) fn NormalizeSigningQuery(url: &mut Url) {
    if url.query().is_some() {
        let wire = url
            .query_pairs()
            .map(|(k, v)| format!("{}={}", Encode(&k, false), Encode(&v, false)))
            .collect::<Vec<_>>()
            .join("&");
        url.set_query(Some(&wire));
    }
}
fn CanonicalQuery(url: &Url) -> String {
    let mut pairs = url
        .query_pairs()
        .map(|(k, v)| (Encode(&k, false), Encode(&v, false)))
        .collect::<Vec<_>>();
    pairs.sort();
    pairs
        .into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&")
}
#[derive(Clone)]
pub struct SignedHeaders {
    headers: HeaderMap,
    canonicalHash: String,
    payloadHash: String,
}
impl fmt::Debug for SignedHeaders {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("SignedHeaders")
            .field("count", &self.headers.len())
            .finish_non_exhaustive()
    }
}
impl SignedHeaders {
    pub fn Headers(&self) -> &HeaderMap {
        &self.headers
    }
    pub fn CanonicalRequestHash(&self) -> &str {
        &self.canonicalHash
    }
    pub fn PayloadHash(&self) -> &str {
        &self.payloadHash
    }
}
/// Sign a replayable wire body at an explicit UTC instant. Caller-supplied
/// Authorization/signing headers are rejected rather than overwritten.
pub struct SigningRequest<'a> {
    pub method: &'a Method,
    pub url: &'a Url,
    pub headers: &'a HeaderMap,
    pub body: &'a [u8],
}
impl fmt::Debug for SigningRequest<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("SigningRequest { .. }")
    }
}
pub fn SignAt(
    credentials: &AwsCredentials,
    region: &str,
    service: SigningService,
    date: &SigningDate,
    request: SigningRequest<'_>,
) -> Result<SignedHeaders, Error> {
    let SigningRequest {
        method,
        url,
        headers,
        body,
    } = request;
    if !Region(region)
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || !(url.scheme() == "https"
            || (url.scheme() == "http"
                && url.host_str().is_some_and(|host| {
                    host.eq_ignore_ascii_case("localhost")
                        || host
                            .trim_matches(['[', ']'])
                            .parse::<std::net::IpAddr>()
                            .is_ok_and(|ip| ip.is_loopback())
                })))
        || body.len() > 128 * 1024 * 1024
    {
        return Err(Error::InvalidRequest("Invalid signing request".into()));
    }
    for name in [
        "authorization",
        "x-amz-content-sha256",
        "x-amz-date",
        "x-amz-security-token",
    ] {
        if headers.contains_key(name) {
            return Err(Error::InvalidRequest("AWS owns signing headers".into()));
        }
    }
    let host = Host(url)?;
    if headers
        .get("host")
        .is_some_and(|h| h.to_str().ok() != Some(host.as_str()))
    {
        return Err(Error::InvalidRequest("Signing host mismatch".into()));
    }
    let payloadHash = Hash(body);
    let mut signed = HeaderMap::new();
    signed.insert(
        "x-amz-date",
        HeaderValue::from_str(date.AsStr())
            .map_err(|_| Error::InvalidRequest("Signing date invalid".into()))?,
    );
    signed.insert(
        "x-amz-content-sha256",
        HeaderValue::from_str(&payloadHash)
            .map_err(|_| Error::InvalidRequest("Signing hash invalid".into()))?,
    );
    if let Some(token) = &credentials.token {
        signed.insert("x-amz-security-token", token.clone());
    }
    let mut canonical: BTreeMap<String, Vec<String>> = BTreeMap::new();
    canonical.insert("host".into(), vec![host]);
    for (name, value) in headers.iter().chain(signed.iter()) {
        if matches!(
            name.as_str(),
            "host"
                | "connection"
                | "expect"
                | "transfer-encoding"
                | "user-agent"
                | "x-amzn-trace-id"
                | "proxy-authorization"
        ) {
            continue;
        }
        let value = value
            .to_str()
            .map_err(|_| Error::InvalidRequest("Non-text signing header".into()))?
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        canonical
            .entry(name.as_str().to_owned())
            .or_default()
            .push(value);
    }
    let names = canonical
        .keys()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(";");
    let headerBlock = canonical
        .iter()
        .map(|(k, v)| format!("{k}:{}\n", v.join(",")))
        .collect::<String>();
    let canonicalRequest = format!(
        "{}\n{}\n{}\n{}\n{}\n{}",
        method.as_str(),
        CanonicalPath(url),
        CanonicalQuery(url),
        headerBlock,
        names,
        payloadHash
    );
    let canonicalHash = Hash(canonicalRequest.as_bytes());
    let day = &date.AsStr()[..8];
    let scope = format!("{day}/{}/{}/aws4_request", region, service.Name());
    let message = format!(
        "AWS4-HMAC-SHA256\n{}\n{}\n{}",
        date.AsStr(),
        scope,
        canonicalHash
    );
    let mut secret = b"AWS4".to_vec();
    secret.extend_from_slice(&credentials.secret);
    let mut signing = Mac(&secret, day.as_bytes());
    secret.fill(0);
    for part in [region, service.Name(), "aws4_request"] {
        let next = Mac(&signing, part.as_bytes());
        signing.fill(0);
        signing = next;
    }
    let signature = Hex(&Mac(&signing, message.as_bytes()));
    signing.fill(0);
    let authorization = format!(
        "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={names}, Signature={signature}",
        credentials.accessKeyId
    );
    let mut auth = HeaderValue::from_str(&authorization)
        .map_err(|_| Error::InvalidRequest("Invalid signed authorization".into()))?;
    auth.set_sensitive(true);
    signed.insert("authorization", auth);
    Ok(SignedHeaders {
        headers: signed,
        canonicalHash,
        payloadHash,
    })
}
