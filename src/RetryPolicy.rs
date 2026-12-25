use reqwest::{
    StatusCode,
    header::{HeaderMap, HeaderValue},
};
use std::time::{Duration, SystemTime};

const MaxServerSeconds: f64 = 120.0;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DelaySource {
    Millis,
    Seconds,
    Backoff,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StopReason {
    NonRetryable,
    RetryDelayExceeded,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Hint {
    pub seconds: Option<f64>,
    pub source: DelaySource,
}
impl Hint {
    fn None() -> Self {
        Self {
            seconds: None,
            source: DelaySource::Backoff,
        }
    }
    fn Number(seconds: f64, source: DelaySource) -> Self {
        Self {
            seconds: Some(seconds),
            source,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Advice {
    Stop(StopReason),
    Wait { duration: Duration },
}
impl Advice {
    pub(crate) fn WaitDuration(self) -> Option<Duration> {
        match self {
            Self::Stop(StopReason::NonRetryable | StopReason::RetryDelayExceeded) => None,
            Self::Wait { duration } => Some(duration),
        }
    }
}

// Parse the source's numeric extensions without converting overflow into a
// short wait. Unsupported non-ASCII/control header bytes are not trusted.
fn Numeric(raw: &str) -> Option<f64> {
    let value = raw.trim_matches(char::is_whitespace);
    let mut normalized = String::with_capacity(value.len());
    let digits: Vec<char> = value.chars().collect();
    for (i, &ch) in digits.iter().enumerate() {
        match ch {
            '_' if i > 0
                && i + 1 < digits.len()
                && Decimal(digits[i - 1]).is_some()
                && Decimal(digits[i + 1]).is_some() => {}
            '_' => return None,
            other => normalized.push(Decimal(other).unwrap_or(other)),
        }
    }
    let parsed = normalized.parse::<f64>().ok()?;
    let literal = matches!(
        normalized.to_ascii_lowercase().as_str(),
        "inf" | "+inf" | "infinity" | "+infinity"
    );
    Some(if parsed == f64::INFINITY && !literal {
        f64::MAX
    } else {
        parsed
    })
}
fn Decimal(c: char) -> Option<char> {
    if c.is_ascii_digit() {
        return Some(c);
    }
    let code = u32::from(c);
    // Pinned UTF-8 cases use Arabic-Indic digits. Extended Arabic-Indic and
    // fullwidth digits also have an unambiguous ASCII numeric representation.
    for start in [0x660, 0x6f0, 0xff10] {
        if (start..start + 10).contains(&code) {
            return char::from_u32(u32::from('0') + code - start);
        }
    }
    None
}
fn Nonstandard(raw: &str) -> bool {
    !raw.is_ascii()
        || raw.contains('_')
        || raw.trim_matches([' ', '\t']).chars().any(char::is_control)
}
fn NegativeUnderflow(raw: &str, number: f64) -> bool {
    number == 0.0
        && raw.trim_start_matches([' ', '\t']).starts_with('-')
        && raw
            .split(['e', 'E'])
            .next()
            .is_some_and(|n| n.chars().any(|c| Decimal(c).is_some_and(|d| d != '0')))
}
fn AbsoluteDate(raw: &str, strict: bool) -> Option<SystemTime> {
    let text = raw.trim_matches([' ', '\t']);
    if let Ok(value) = httpdate::parse_http_date(text) {
        return Some(value);
    }
    // Source fallback dates after a rejected millisecond header must be
    // exact. Without one, a valid IMF-fixdate prefix even with untrusted
    // trailing text is an excessive-hint guard, not permission to retry early.
    if !strict
        && text.is_ascii()
        && text.len() > 29
        && text.as_bytes().get(29).is_some_and(u8::is_ascii_whitespace)
    {
        return httpdate::parse_http_date(&text[..29]).ok();
    }
    None
}
fn DateOffset(date: SystemTime, now: SystemTime) -> f64 {
    match date.duration_since(now) {
        Ok(d) => d.as_secs_f64(),
        Err(e) => -e.duration().as_secs_f64(),
    }
}
fn HeaderText(value: &HeaderValue) -> Option<&str> {
    std::str::from_utf8(value.as_bytes()).ok()
}

pub(crate) fn RetryHint(headers: &HeaderMap, now: SystemTime) -> Hint {
    let mut rejected = Hint::None();
    let mut requirePositive = false;
    for (name, source, divisor) in [
        ("retry-after-ms", DelaySource::Millis, 1000.0),
        ("retry-after", DelaySource::Seconds, 1.0),
    ] {
        let Some(raw) = headers.get(name) else {
            continue;
        };
        let Some(raw) = HeaderText(raw) else {
            return if rejected.seconds.is_some() {
                rejected
            } else {
                Hint::Number(f64::MAX, source)
            };
        };
        let paired = source == DelaySource::Millis && headers.contains_key("retry-after");
        let nonstandard = (paired || rejected.seconds.is_some()) && Nonstandard(raw);
        if rejected.seconds.is_some() && nonstandard {
            return rejected;
        }
        let Some(number) = Numeric(raw) else {
            if raw
                .chars()
                .any(|c| !c.is_ascii() && c.is_numeric() && Decimal(c).is_none())
            {
                return Hint::Number(f64::MAX, source);
            }
            continue;
        };
        // Numeric overflow is represented by a finite sentinel, before any
        // scaling, exactly so admission cannot silently use short backoff.
        if number == f64::MAX {
            return Hint::Number(f64::MAX, source);
        }
        let delay = number / divisor;
        if paired {
            if nonstandard && delay.is_finite() && delay > MaxServerSeconds {
                return Hint::Number(f64::MAX, source);
            }
            requirePositive = !number.is_finite()
                || ((nonstandard || NegativeUnderflow(raw, number))
                    && number >= 0.0
                    && delay <= MaxServerSeconds);
        }
        if source == DelaySource::Millis
            && (requirePositive || (number.is_finite() && number < 0.0))
        {
            rejected = Hint::Number(delay, source);
            continue;
        }
        if rejected.seconds.is_some()
            && (!number.is_finite() || number < 0.0 || (requirePositive && number == 0.0))
        {
            return rejected;
        }
        return Hint::Number(delay, source);
    }
    let Some(raw) = headers.get("retry-after").and_then(HeaderText) else {
        return rejected;
    };
    let Some(date) = AbsoluteDate(raw, rejected.seconds.is_some()) else {
        return rejected;
    };
    let delay = DateOffset(date, now);
    if rejected.seconds.is_some() && (delay < 0.0 || (requirePositive && delay == 0.0)) {
        return rejected;
    }
    Hint::Number(delay, DelaySource::Seconds)
}

// A direct policy timeout calculation is distinct from admission. A caller
// must apply Plan (which refuses excessive positive delays) before sleeping.
fn Suggested(hint: Hint, attempt: u32, jitter: f64) -> (Duration, DelaySource) {
    if let Some(value) = hint
        .seconds
        .filter(|v| v.is_finite() && *v <= MaxServerSeconds && *v > 0.0)
    {
        return (Duration::from_secs_f64(value.max(0.0)), hint.source);
    }
    let exponential = 0.5 * f64::from(1u32 << attempt.min(4));
    let jitter = if jitter.is_finite() {
        jitter.clamp(0.0, 1.0)
    } else {
        0.0
    };
    (
        Duration::from_secs_f64(exponential.min(8.0) * (1.0 - 0.25 * jitter)),
        DelaySource::Backoff,
    )
}
pub(crate) fn Plan(
    status: StatusCode,
    headers: &HeaderMap,
    attempt: u32,
    now: SystemTime,
    jitter: f64,
) -> Advice {
    let explicit = headers.get("x-should-retry").and_then(|v| v.to_str().ok());
    if explicit.is_some_and(|v| v.eq_ignore_ascii_case("false")) {
        return Advice::Stop(StopReason::NonRetryable);
    }
    let hint = RetryHint(headers, now);
    if hint
        .seconds
        .is_some_and(|s| s.is_finite() && s > MaxServerSeconds)
    {
        return Advice::Stop(StopReason::RetryDelayExceeded);
    }
    if explicit != Some("true") && !matches!(status.as_u16(), 408 | 409 | 429 | 500..=599) {
        return Advice::Stop(StopReason::NonRetryable);
    }
    let (duration, _) = Suggested(hint, attempt, jitter);
    Advice::Wait { duration }
}
pub(crate) fn ConnectionDelay(attempt: u32, jitter: f64) -> Duration {
    Suggested(Hint::None(), attempt, jitter).0
}

#[cfg(test)]
#[path = "RetryPolicyTests.rs"]
mod Tests;
