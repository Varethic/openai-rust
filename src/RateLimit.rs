//! Explicit immutable retry budget for HTTP 429. Scope starts when constructed;
//! it never changes the request's existing timeout or replay safety policy.
use crate::{
    ApiError,
    ClientModule::RequestId,
    Error, ErrorBodyRetention,
    RetryObservation::{RetryDelaySource, RetryStopReason},
    RetryPolicyModule::{ConnectionDelay, DelaySource, RetryHint},
};
use reqwest::{Response, header::HeaderMap};
use std::time::{Duration, SystemTime};
use tokio::time::Instant;

const MaxBudget: Duration = Duration::from_secs(86_400);
const DefaultSavedErrorBytes: usize = 4 * 1024 * 1024;
const MaxSavedErrorBytes: usize = 32 * 1024 * 1024;
const CaptureCap: Duration = Duration::from_millis(25);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RateLimitBudget {
    deadline: Instant,
    maxSavedErrorBytes: Option<usize>,
}
impl RateLimitBudget {
    /// Zero is valid and refuses a subsequent HTTP 429 retry. The native
    /// duration and capture limits are explicit bounds, not Python numeric coercion.
    pub fn New(duration: Duration, maxSavedErrorBytes: Option<usize>) -> Result<Self, Error> {
        if duration > MaxBudget || maxSavedErrorBytes.is_some_and(|v| v > MaxSavedErrorBytes) {
            return Err(Error::InvalidRequest(
                "Rate-limit retry budget exceeds native bounds".into(),
            ));
        }
        let deadline = Instant::now()
            .checked_add(duration)
            .ok_or_else(|| Error::InvalidRequest("Invalid rate-limit deadline".into()))?;
        Ok(Self {
            deadline,
            maxSavedErrorBytes,
        })
    }
    pub fn Nest(
        self,
        duration: Duration,
        maxSavedErrorBytes: Option<usize>,
    ) -> Result<Self, Error> {
        Ok(self.Intersect(Self::New(duration, maxSavedErrorBytes)?))
    }
    pub fn Intersect(self, other: Self) -> Self {
        Self {
            deadline: self.deadline.min(other.deadline),
            maxSavedErrorBytes: match (self.maxSavedErrorBytes, other.maxSavedErrorBytes) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, None) | (None, a) => a,
            },
        }
    }
    pub fn Deadline(&self) -> Instant {
        self.deadline
    }
    pub fn Remaining(&self) -> Duration {
        self.deadline.saturating_duration_since(Instant::now())
    }
    pub fn SavedErrorBytes(&self) -> usize {
        self.maxSavedErrorBytes.unwrap_or(DefaultSavedErrorBytes)
    }
    pub(crate) fn Combine(a: Option<Self>, b: Option<Self>) -> Option<Self> {
        match (a, b) {
            (Some(a), Some(b)) => Some(a.Intersect(b)),
            (a, None) | (None, a) => a,
        }
    }
    pub(crate) fn CanWait(&self, delay: Duration, requestDeadline: Instant) -> bool {
        delay
            < self
                .deadline
                .min(requestDeadline)
                .saturating_duration_since(Instant::now())
    }
    pub(crate) fn CaptureWindow(
        &self,
        delay: Option<Duration>,
        requestDeadline: Instant,
    ) -> Duration {
        match delay {
            Some(delay) => CaptureCap.min(
                self.deadline
                    .min(requestDeadline)
                    .saturating_duration_since(Instant::now())
                    .saturating_sub(delay)
                    / 2,
            ),
            // A final refusal preserves status and headers even if the response
            // body stalls. A brief independent capture only reads complete bytes.
            None => CaptureCap.min(requestDeadline.saturating_duration_since(Instant::now())),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct RateLimitWait {
    relative: Duration,
    absolute: Option<SystemTime>,
    pub serverDelay: Option<f64>,
    pub source: RetryDelaySource,
}
impl RateLimitWait {
    pub(crate) fn Delay(self, now: SystemTime) -> Duration {
        self.absolute.map_or(self.relative, |date| {
            date.duration_since(now).unwrap_or(Duration::ZERO)
        })
    }
}
pub(crate) fn Plan429(
    budget: RateLimitBudget,
    headers: &HeaderMap,
    attempt: u32,
    jitter: f64,
    now: SystemTime,
    requestDeadline: Instant,
) -> Result<RateLimitWait, RetryStopReason> {
    if headers
        .get("x-should-retry")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.eq_ignore_ascii_case("false"))
    {
        return Err(RetryStopReason::NonRetryable);
    }
    let hint = RetryHint(headers, now);
    let mut wait = RateLimitWait {
        relative: ConnectionDelay(attempt, jitter),
        absolute: None,
        serverDelay: hint.seconds.filter(|s| s.is_finite()),
        source: RetryDelaySource::Backoff,
    };
    if let Some(seconds) = hint.seconds.filter(|s| s.is_finite() && *s > 0.0) {
        let value = Duration::try_from_secs_f64(seconds)
            .map_err(|_| RetryStopReason::RetryDelayExceeded)?;
        let (name, divisor, source) = match hint.source {
            DelaySource::Millis => ("retry-after-ms", 1000.0, RetryDelaySource::RetryAfterMs),
            DelaySource::Seconds => ("retry-after", 1.0, RetryDelaySource::RetryAfter),
            DelaySource::Backoff => return Err(RetryStopReason::RetryDelayExceeded),
        };
        let raw = headers
            .get(name)
            .and_then(|h| h.to_str().ok())
            .map(|s| s.trim_matches([' ', '\t']));
        let absolute = if hint.source == DelaySource::Seconds {
            raw.and_then(|s| httpdate::parse_http_date(s).ok())
                .filter(|d| {
                    d.duration_since(now)
                        .is_ok_and(|x| (x.as_secs_f64() - seconds).abs() < 1e-6)
                })
        } else {
            None
        };
        // The legacy strict parser can retain malformed/excessive hints
        // solely to refuse them. Only a fully valid ASCII numeric or date
        // may gain the explicit 429 budget's extended-delay permission.
        let strictNumeric = raw
            .and_then(|s| s.parse::<f64>().ok())
            .is_some_and(|v| v.is_finite() && v > 0.0 && (v / divisor - seconds).abs() < 1e-6);
        if seconds > 120.0 && !strictNumeric && absolute.is_none() {
            return Err(RetryStopReason::RetryDelayExceeded);
        }
        wait.relative = value;
        wait.absolute = absolute;
        wait.source = source;
    }
    if !budget.CanWait(wait.Delay(now), requestDeadline) {
        return Err(RetryStopReason::RetryDelayExceeded);
    }
    Ok(wait)
}

pub(crate) async fn Capture429(
    mut response: Response,
    budget: RateLimitBudget,
    responseLimit: usize,
    window: Duration,
) -> ApiError {
    let status = response.status();
    let headers = response.headers().clone();
    let requestId = RequestId(&headers);
    let limit = budget.SavedErrorBytes().min(responseLimit);
    let captured = if limit == 0 {
        Err(ErrorBodyRetention::Omitted)
    } else if response.content_length().is_some_and(|n| n > limit as u64) {
        Err(ErrorBodyRetention::TooLarge)
    } else if window.is_zero() {
        Err(ErrorBodyRetention::Deadline)
    } else {
        match tokio::time::timeout(window, async {
            let mut body = Vec::new();
            loop {
                match response.chunk().await {
                    Ok(Some(chunk)) => {
                        if chunk.len() > limit.saturating_sub(body.len()) {
                            return Err(ErrorBodyRetention::TooLarge);
                        }
                        body.extend_from_slice(&chunk);
                    }
                    Ok(None) => return Ok(body),
                    Err(_) => return Err(ErrorBodyRetention::Incomplete),
                }
            }
        })
        .await
        {
            Ok(result) => result,
            Err(_) => Err(ErrorBodyRetention::Deadline),
        }
    };
    // The body is either complete or absent, never mistaken for a complete
    // truncated error payload. Headers and request ID survive all outcomes.
    let (body, retention) = match captured {
        Ok(body) => (body, ErrorBodyRetention::Complete),
        Err(reason) => (Vec::new(), reason),
    };
    ApiError::New(status, requestId, body)
        .WithHeaders(headers)
        .WithRetention(retention)
}

#[cfg(test)]
mod Tests {
    use super::*;
    use reqwest::header::HeaderValue;
    #[test]
    fn NestedScopeCanOnlyTightenDeadlineAndAllowance() {
        let outer = RateLimitBudget::New(Duration::from_secs(60), Some(12)).unwrap();
        let long = outer.Nest(Duration::from_secs(90), Some(99)).unwrap();
        assert_eq!(long.Deadline(), outer.Deadline());
        assert_eq!(long.SavedErrorBytes(), 12);
        let short = outer.Nest(Duration::from_secs(10), Some(0)).unwrap();
        assert!(short.Deadline() < outer.Deadline());
        assert_eq!(short.SavedErrorBytes(), 0);
        let noAllowance = outer.Nest(Duration::from_secs(90), None).unwrap();
        assert_eq!(noAllowance.SavedErrorBytes(), 12);
        assert_eq!(
            RateLimitBudget::New(Duration::ZERO, None)
                .unwrap()
                .SavedErrorBytes(),
            4 << 20
        );
        assert!(RateLimitBudget::New(Duration::from_secs(86401), None).is_err());
        assert!(RateLimitBudget::New(Duration::ZERO, Some(32 * 1024 * 1024 + 1)).is_err());
    }
    #[test]
    fn ExplicitScopeAdmitsLongValid429HintButRejectsUnsafeOrOverBudget() {
        let budget = RateLimitBudget::New(Duration::from_secs(150), None).unwrap();
        let deadline = Instant::now() + Duration::from_secs(180);
        let mut headers = HeaderMap::new();
        headers.insert("retry-after", HeaderValue::from_static("130"));
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        let wait = Plan429(budget, &headers, 0, 0.0, now, deadline).unwrap();
        assert_eq!(wait.Delay(now), Duration::from_secs(130));
        assert_eq!(wait.source, RetryDelaySource::RetryAfter);
        headers.insert("retry-after", HeaderValue::from_static("151"));
        assert!(matches!(
            Plan429(budget, &headers, 0, 0.0, now, deadline),
            Err(RetryStopReason::RetryDelayExceeded)
        ));
        headers.insert("retry-after", HeaderValue::from_static("9e999"));
        assert!(matches!(
            Plan429(budget, &headers, 0, 0.0, now, deadline),
            Err(RetryStopReason::RetryDelayExceeded)
        ));
        headers.insert("retry-after", HeaderValue::from_static("130"));
        headers.insert("x-should-retry", HeaderValue::from_static("false"));
        assert!(matches!(
            Plan429(budget, &headers, 0, 0.0, now, deadline),
            Err(RetryStopReason::NonRetryable)
        ));
    }
    #[test]
    fn DateDelayShrinksButRelativeHintRemainsStable() {
        let budget = RateLimitBudget::New(Duration::from_secs(30), None).unwrap();
        let deadline = Instant::now() + Duration::from_secs(60);
        let start = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        let date = start + Duration::from_secs(20);
        let mut h = HeaderMap::new();
        h.insert(
            "retry-after",
            HeaderValue::from_str(&httpdate::fmt_http_date(date)).unwrap(),
        );
        let wait = Plan429(budget, &h, 0, 0.0, start, deadline).unwrap();
        assert_eq!(wait.Delay(start), Duration::from_secs(20));
        assert_eq!(
            wait.Delay(start + Duration::from_secs(7)),
            Duration::from_secs(13)
        );
        assert_eq!(wait.Delay(date + Duration::from_secs(1)), Duration::ZERO);
        h.insert("retry-after", HeaderValue::from_static("20"));
        let wait = Plan429(budget, &h, 0, 0.0, start, deadline).unwrap();
        assert_eq!(
            wait.Delay(start + Duration::from_secs(7)),
            Duration::from_secs(20)
        );
        let empty = HeaderMap::new();
        let zero = RateLimitBudget::New(Duration::ZERO, None).unwrap();
        assert!(matches!(
            Plan429(zero, &empty, 0, 0.0, start, deadline),
            Err(RetryStopReason::RetryDelayExceeded)
        ));
        let fallback = Plan429(budget, &empty, 0, 0.0, start, deadline).unwrap();
        assert_eq!(fallback.Delay(start), Duration::from_millis(500));
        assert_eq!(fallback.source, RetryDelaySource::Backoff);
    }
}
