use crate::Error;
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};
use std::{
    fmt,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use tokio::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetryReason {
    Http,
    Connection,
    Timeout,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RetryDelaySource {
    #[serde(rename = "retry-after-ms")]
    RetryAfterMs,
    #[serde(rename = "retry-after")]
    RetryAfter,
    #[serde(rename = "backoff")]
    Backoff,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CallOutcome {
    Success,
    Error,
    Cancelled,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetryStopReason {
    Success,
    Cancelled,
    RetriesExhausted,
    StreamingBody,
    RetryDelayExceeded,
    NonRetryable,
    Error,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct RetryEvent {
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "status_code")]
    pub statusCode: Option<u16>,
    #[serde(rename = "request_id")]
    pub requestId: Option<String>,
    pub attempt: u32,
    #[serde(rename = "next_attempt")]
    pub nextAttempt: u32,
    #[serde(rename = "max_attempts")]
    pub maxAttempts: u32,
    pub reason: RetryReason,
    #[serde(rename = "server_delay")]
    pub serverDelay: Option<f64>,
    #[serde(rename = "planned_delay")]
    pub plannedDelay: f64,
    #[serde(rename = "delay_source")]
    pub delaySource: RetryDelaySource,
}
impl fmt::Debug for RetryEvent {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("RetryEvent")
            .field("callId", &self.callId)
            .field("statusCode", &self.statusCode)
            .field("attempt", &self.attempt)
            .field("nextAttempt", &self.nextAttempt)
            .field("reason", &self.reason)
            .field("plannedDelay", &self.plannedDelay)
            .field("delaySource", &self.delaySource)
            .finish_non_exhaustive()
    }
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct CallFinishedEvent {
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "status_code")]
    pub statusCode: Option<u16>,
    #[serde(rename = "request_id")]
    pub requestId: Option<String>,
    pub outcome: CallOutcome,
    #[serde(rename = "stop_reason")]
    pub stopReason: RetryStopReason,
    #[serde(rename = "attempts_sent")]
    pub attemptsSent: u32,
    #[serde(rename = "retries_sent")]
    pub retriesSent: u32,
    #[serde(rename = "total_wait")]
    pub totalWait: f64,
    pub elapsed: f64,
}
impl fmt::Debug for CallFinishedEvent {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("CallFinishedEvent")
            .field("callId", &self.callId)
            .field("statusCode", &self.statusCode)
            .field("outcome", &self.outcome)
            .field("stopReason", &self.stopReason)
            .field("attemptsSent", &self.attemptsSent)
            .field("retriesSent", &self.retriesSent)
            .field("totalWait", &self.totalWait)
            .field("elapsed", &self.elapsed)
            .finish_non_exhaustive()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetryDecision {
    Continue,
    Cancel,
}
pub type RetryCallback = Arc<dyn Fn(&RetryEvent) -> RetryDecision + Send + Sync + 'static>;
pub type CallFinishedCallback = Arc<dyn Fn(&CallFinishedEvent) + Send + Sync + 'static>;
#[derive(Clone, Default)]
pub struct CallObservers {
    retry: Option<RetryCallback>,
    finished: Option<CallFinishedCallback>,
}
impl fmt::Debug for CallObservers {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("CallObservers")
            .field("hasRetry", &self.retry.is_some())
            .field("hasFinished", &self.finished.is_some())
            .finish()
    }
}
impl CallObservers {
    pub fn New() -> Self {
        Self::default()
    }
    pub fn WithRetry(
        mut self,
        observer: impl Fn(&RetryEvent) -> RetryDecision + Send + Sync + 'static,
    ) -> Self {
        self.retry = Some(Arc::new(observer));
        self
    }
    pub fn WithFinished(
        mut self,
        observer: impl Fn(&CallFinishedEvent) + Send + Sync + 'static,
    ) -> Self {
        self.finished = Some(Arc::new(observer));
        self
    }
    // A fallible diagnostic must not suppress a successful request or alter the retry policy. Panics are still native Rust panics.
    pub fn WithTryRetry<E>(
        self,
        observer: impl Fn(&RetryEvent) -> Result<RetryDecision, E> + Send + Sync + 'static,
    ) -> Self {
        self.WithRetry(move |event| observer(event).unwrap_or(RetryDecision::Continue))
    }
    pub fn WithTryFinished<E>(
        self,
        observer: impl Fn(&CallFinishedEvent) -> Result<(), E> + Send + Sync + 'static,
    ) -> Self {
        self.WithFinished(move |event| {
            let _ = observer(event);
        })
    }
    pub fn WithoutRetry(mut self) -> Self {
        self.retry = None;
        self
    }
    pub fn WithoutFinished(mut self) -> Self {
        self.finished = None;
        self
    }
}
static FallbackSequence: AtomicU64 = AtomicU64::new(0);
fn CallId() -> String {
    let mut bytes = [0u8; 16];
    if SystemRandom::new().fill(&mut bytes).is_err() {
        return format!(
            "native-fallback-{:016x}",
            FallbackSequence.fetch_add(1, Ordering::Relaxed)
        );
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    const Hex: &[u8; 16] = b"0123456789abcdef";
    let mut id = String::with_capacity(32);
    for byte in bytes {
        id.push(Hex[(byte >> 4) as usize] as char);
        id.push(Hex[(byte & 0x0f) as usize] as char);
    }
    id
}

pub(crate) struct RetrySchedule {
    pub attempt: u32,
    pub maxRetries: u32,
    pub reason: RetryReason,
    pub serverDelay: Option<f64>,
    pub planned: Duration,
    pub source: RetryDelaySource,
}
pub(crate) struct CallObservation {
    observers: CallObservers,
    started: Instant,
    callId: String,
    statusCode: Option<u16>,
    requestId: Option<String>,
    attemptsSent: u32,
    totalWait: Duration,
    stopReason: RetryStopReason,
    finished: bool,
}
impl CallObservation {
    pub(crate) fn New(observers: CallObservers) -> Self {
        Self {
            observers,
            started: Instant::now(),
            callId: CallId(),
            statusCode: None,
            requestId: None,
            attemptsSent: 0,
            totalWait: Duration::ZERO,
            stopReason: RetryStopReason::Error,
            finished: false,
        }
    }
    pub(crate) fn BeginSend(&mut self) {
        self.statusCode = None;
        self.requestId = None;
        self.attemptsSent = self.attemptsSent.saturating_add(1);
    }
    pub(crate) fn Response(&mut self, status: u16, requestId: Option<String>) {
        self.statusCode = Some(status);
        self.requestId = requestId;
    }
    pub(crate) fn Stop(&mut self, reason: RetryStopReason) {
        self.stopReason = reason;
    }
    pub(crate) fn BeforeRetry(&mut self, p: RetrySchedule) -> Result<(), Error> {
        if let Some(observer) = &self.observers.retry {
            let event = RetryEvent {
                callId: self.callId.clone(),
                statusCode: self.statusCode,
                requestId: self.requestId.clone(),
                attempt: p.attempt + 1,
                nextAttempt: p.attempt + 2,
                maxAttempts: p.maxRetries + 1,
                reason: p.reason,
                serverDelay: p.serverDelay.filter(|v| v.is_finite()),
                plannedDelay: p.planned.as_secs_f64(),
                delaySource: p.source,
            };
            if observer(&event) == RetryDecision::Cancel {
                self.stopReason = RetryStopReason::Cancelled;
                return Err(Error::Cancelled);
            }
        }
        Ok(())
    }
    pub(crate) async fn Wait(&mut self, duration: Duration) {
        let _measured = MeasuredWait {
            started: Instant::now(),
            total: &mut self.totalWait,
        };
        tokio::time::sleep(duration).await;
    }
    pub(crate) fn Finish(&mut self, outcome: CallOutcome) -> Arc<CallFinishedEvent> {
        let summary = Arc::new(CallFinishedEvent {
            callId: self.callId.clone(),
            statusCode: self.statusCode,
            requestId: self.requestId.clone(),
            outcome,
            stopReason: match outcome {
                CallOutcome::Success => RetryStopReason::Success,
                CallOutcome::Cancelled => RetryStopReason::Cancelled,
                CallOutcome::Error => self.stopReason,
            },
            attemptsSent: self.attemptsSent,
            retriesSent: self.attemptsSent.saturating_sub(1),
            totalWait: self.totalWait.as_secs_f64(),
            elapsed: self.started.elapsed().as_secs_f64(),
        });
        if !self.finished {
            self.finished = true;
            if let Some(observer) = &self.observers.finished {
                observer(&summary);
            }
        }
        summary
    }
}
struct MeasuredWait<'a> {
    started: Instant,
    total: &'a mut Duration,
}
impl Drop for MeasuredWait<'_> {
    fn drop(&mut self) {
        *self.total = self.total.saturating_add(self.started.elapsed());
    }
}
impl Drop for CallObservation {
    fn drop(&mut self) {
        if !self.finished && !std::thread::panicking() {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = self.Finish(CallOutcome::Cancelled);
            }));
        }
    }
}
