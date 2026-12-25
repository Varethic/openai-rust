#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{ReadRequest, Recorded, TestResult};
use openai::{
    Client, Config, Error, ErrorBodyRetention, RateLimitBudget, RequestOptions,
    RetryObservation::{
        CallFinishedEvent, CallObservers, CallOutcome, RetryDecision, RetryStopReason,
    },
};
use reqwest::Method;
use std::{
    io::Write,
    net::TcpListener,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

const LIMIT: &str = r#"{"error":{"message":"original limited","type":"fixture"}}"#;
const OK: &str = r#"{"ok":true}"#;
struct Reply {
    status: &'static str,
    id: &'static str,
    extra: &'static str,
    body: &'static str,
}
fn Limit() -> Reply {
    Reply {
        status: "429 Too Many Requests",
        id: "original-429",
        extra: "Retry-After-Ms: 1\r\n",
        body: LIMIT,
    }
}
fn Success() -> Reply {
    Reply {
        status: "200 OK",
        id: "ok",
        extra: "",
        body: OK,
    }
}
struct Scenario {
    client: Client,
    worker: thread::JoinHandle<Result<Vec<Recorded>, String>>,
}
impl Scenario {
    fn New(responses: Vec<Reply>) -> Result<Self, Box<dyn std::error::Error>> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?;
        let worker = thread::spawn(move || {
            let mut records = Vec::new();
            for reply in responses {
                let until = Instant::now() + Duration::from_secs(10);
                let mut stream = loop {
                    match listener.accept() {
                        Ok((s, _)) => break s,
                        Err(e)
                            if e.kind() == std::io::ErrorKind::WouldBlock
                                && Instant::now() < until =>
                        {
                            thread::sleep(Duration::from_millis(4))
                        }
                        Err(e) => return Err(e.to_string()),
                    }
                };
                records.push(ReadRequest(&mut stream)?);
                stream
                    .set_write_timeout(Some(Duration::from_secs(3)))
                    .map_err(|e| e.to_string())?;
                write!(stream,"HTTP/1.1 {}\r\nContent-Type: application/json\r\nX-Request-ID: {}\r\n{}Content-Length: {}\r\nConnection: close\r\n\r\n{}",reply.status,reply.id,reply.extra,reply.body.len(),reply.body).map_err(|e|e.to_string())?;
                stream.flush().map_err(|e| e.to_string())?;
            }
            Ok(records)
        });
        let client = Client::New(
            Config::New("synthetic")?
                .WithBaseUrl(&format!("http://{address}/v1"))?
                .WithTimeout(Duration::from_secs(6))?
                .WithMaxRetries(2)?,
        )?;
        Ok(Self { client, worker })
    }
    fn Finish(self, count: usize) -> TestResult {
        let requests = self.worker.join().map_err(|_| "fixture panicked")??;
        assert_eq!(requests.len(), count);
        assert!(requests.iter().all(
            |r| r.headers.get("authorization").map(String::as_str) == Some("Bearer synthetic")
        ));
        Ok(())
    }
}
fn AssertOriginal(error: Error, retention: ErrorBodyRetention) -> TestResult {
    let Error::Api(api) = error else {
        return Err("expected original API status error".into());
    };
    assert_eq!(api.status.as_u16(), 429);
    assert_eq!(api.requestId.as_deref(), Some("original-429"));
    assert_eq!(
        api.Headers()
            .get("retry-after-ms")
            .and_then(|h| h.to_str().ok()),
        Some("1")
    );
    assert_eq!(api.BodyRetention(), retention);
    if retention == ErrorBodyRetention::Complete {
        assert_eq!(api.Body(), LIMIT.as_bytes());
        assert_eq!(
            api.details.as_ref().and_then(|d| d.message.as_deref()),
            Some("original limited")
        );
    } else {
        assert!(api.Body().is_empty());
        assert!(api.details.is_none());
    }
    assert!(!format!("{api:?}").contains("original limited"));
    Ok(())
}
type FinishedEvents = Arc<Mutex<Vec<CallFinishedEvent>>>;
fn ObserveFinished() -> (CallObservers, FinishedEvents) {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let copied = calls.clone();
    (
        CallObservers::New()
            .WithFinished(move |event| copied.lock().expect("fixture lock").push(event.clone())),
        calls,
    )
}
#[tokio::test]
async fn ZeroRateLimitBudgetDoesNotPreventFirstSendButRefuses429Retry() -> TestResult {
    let scenario = Scenario::New(vec![Success()])?;
    let client = scenario
        .client
        .WithRateLimitBudget(RateLimitBudget::New(Duration::ZERO, None)?);
    let value = client.RequestRaw(Method::GET, "models", &[], None).await?;
    assert_eq!(value.status.as_u16(), 200);
    scenario.Finish(1)?;
    let scenario = Scenario::New(vec![Limit()])?;
    let (observers, calls) = ObserveFinished();
    let client = scenario
        .client
        .WithRateLimitBudget(RateLimitBudget::New(Duration::ZERO, None)?)
        .WithCallObservers(observers);
    let error = client
        .RequestRaw(Method::GET, "models", &[], None)
        .await
        .err()
        .ok_or("unexpected replay success")?;
    AssertOriginal(error, ErrorBodyRetention::Complete)?;
    {
        let events = calls.lock().expect("fixture lock");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].statusCode, Some(429));
        assert_eq!(events[0].attemptsSent, 1);
        assert_eq!(events[0].totalWait, 0.0);
        assert_eq!(events[0].stopReason, RetryStopReason::RetryDelayExceeded);
    }
    scenario.Finish(1)
}
#[tokio::test]
async fn Explicit429BudgetRetriesAndPreservesSummaryAndFirstHint() -> TestResult {
    let scenario = Scenario::New(vec![Limit(), Success()])?;
    let client = scenario
        .client
        .WithRateLimitBudget(RateLimitBudget::New(Duration::from_secs(3), None)?);
    let events = Arc::new(Mutex::new(Vec::new()));
    let captured = events.clone();
    let client = client.WithCallObservers(CallObservers::New().WithRetry(move |event| {
        captured.lock().expect("fixture lock").push(event.clone());
        RetryDecision::Continue
    }));
    let response = client.RequestRaw(Method::GET, "models", &[], None).await?;
    assert_eq!(response.Body(), OK.as_bytes());
    let summary = response.CallSummary().ok_or("missing summary")?;
    assert_eq!(summary.outcome, CallOutcome::Success);
    assert_eq!(summary.attemptsSent, 2);
    assert_eq!(summary.retriesSent, 1);
    {
        let events = events.lock().expect("fixture lock");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].statusCode, Some(429));
        assert_eq!(events[0].requestId.as_deref(), Some("original-429"));
        assert_eq!(events[0].plannedDelay, 0.001);
    }
    scenario.Finish(2)
}
#[tokio::test]
async fn ExpiryAfterObserverNotificationRetainsOriginal429WithoutReplay() -> TestResult {
    let scenario = Scenario::New(vec![Limit()])?;
    let (observers, calls) = ObserveFinished();
    let notifications = Arc::new(Mutex::new(0usize));
    let seen = notifications.clone();
    let scope = RateLimitBudget::New(Duration::from_secs(2), None)?;
    let observers = observers.WithRetry(move |event| {
        assert_eq!(event.statusCode, Some(429));
        *seen.lock().expect("fixture lock") += 1;
        // Explicitly expire the existing scope after notification and before
        // scheduling a wait. Do not simulate a server or alter deadline state.
        thread::sleep(scope.Remaining() + Duration::from_millis(25));
        RetryDecision::Continue
    });
    let client = scenario
        .client
        .WithRateLimitBudget(scope)
        .WithCallObservers(observers);
    let error = client
        .RequestRaw(Method::GET, "models", &[], None)
        .await
        .err()
        .ok_or("unexpected success")?;
    AssertOriginal(error, ErrorBodyRetention::Complete)?;
    assert_eq!(*notifications.lock().expect("fixture lock"), 1);
    {
        let events = calls.lock().expect("fixture lock");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].statusCode, Some(429));
        assert_eq!(events[0].requestId.as_deref(), Some("original-429"));
        assert_eq!(events[0].attemptsSent, 1);
        assert_eq!(events[0].totalWait, 0.0);
        assert_eq!(events[0].stopReason, RetryStopReason::RetryDelayExceeded);
    }
    scenario.Finish(1)
}
#[tokio::test]
async fn Saved429BodyAllowanceIsCompleteOrExplicitlyAbsent() -> TestResult {
    for (allowance, retention) in [
        (0, ErrorBodyRetention::Omitted),
        (2, ErrorBodyRetention::TooLarge),
    ] {
        let scenario = Scenario::New(vec![Limit()])?;
        let client = scenario
            .client
            .WithRateLimitBudget(RateLimitBudget::New(Duration::ZERO, Some(allowance))?);
        let error = client
            .RequestRaw(Method::GET, "models", &[], None)
            .await
            .err()
            .ok_or("unexpected success")?;
        AssertOriginal(error, retention)?;
        scenario.Finish(1)?;
    }
    Ok(())
}
#[tokio::test]
async fn ScopedRequestCannotWidenClientBudgetAndDoesNotReplayUnsafeMutation() -> TestResult {
    let scenario = Scenario::New(vec![Limit()])?;
    let client = scenario
        .client
        .WithRateLimitBudget(RateLimitBudget::New(Duration::ZERO, None)?);
    let options = RequestOptions::New().WithRateLimitBudget(RateLimitBudget::New(
        Duration::from_secs(60),
        Some(3 << 20),
    )?);
    let error = client
        .RequestRawWithOptions(Method::GET, "models", &[], None, &options)
        .await
        .err()
        .ok_or("unexpected success")?;
    AssertOriginal(error, ErrorBodyRetention::Complete)?;
    scenario.Finish(1)?;
    let scenario = Scenario::New(vec![Limit()])?;
    let (observers, calls) = ObserveFinished();
    let client = scenario
        .client
        .WithRateLimitBudget(RateLimitBudget::New(Duration::from_secs(60), None)?)
        .WithCallObservers(observers);
    let error = client
        .RequestRaw(
            Method::POST,
            "responses",
            &[],
            Some(&serde_json::json!({"model":"synthetic"})),
        )
        .await
        .err()
        .ok_or("unexpected mutation replay")?;
    AssertOriginal(error, ErrorBodyRetention::Complete)?;
    {
        let events = calls.lock().expect("fixture lock");
        assert_eq!(events[0].attemptsSent, 1);
        assert_eq!(events[0].stopReason, RetryStopReason::NonRetryable);
    }
    scenario.Finish(1)
}
#[tokio::test]
async fn Explicit429ScopeDoesNotAlterOrdinary503RetryPolicy() -> TestResult {
    let reply = Reply {
        status: "503 Service Unavailable",
        id: "service-unavailable",
        extra: "Retry-After-Ms: 1\r\n",
        body: LIMIT,
    };
    let scenario = Scenario::New(vec![reply, Success()])?;
    let client = scenario
        .client
        .WithRateLimitBudget(RateLimitBudget::New(Duration::ZERO, None)?);
    let response = client.RequestRaw(Method::GET, "models", &[], None).await?;
    assert_eq!(response.status.as_u16(), 200);
    assert_eq!(
        response
            .CallSummary()
            .ok_or("missing summary")?
            .attemptsSent,
        2
    );
    scenario.Finish(2)
}
