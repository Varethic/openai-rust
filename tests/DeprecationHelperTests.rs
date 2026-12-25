#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{Mock, TestResult};
use openai::Deprecation::{DeprecationNotice, Notices, OperationDeprecation};
use openai::ExtraResources::{
    GenBetaThreadsCreateAndRunRequest, GenBetaThreadsRunsCreateRequest,
    GenBetaThreadsRunsSubmitToolOutputsRequest,
};
use openai::SpecialResources::VideoCreateRequest;
use openai::Workflows::PollOptions;
use openai::{Client, Config, RequestOptions};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

type ObservedNotices = Arc<Mutex<Vec<DeprecationNotice>>>;

fn ObserverConfig() -> Result<(Config, ObservedNotices), openai::Error> {
    let events = Arc::new(Mutex::new(Vec::new()));
    let captured = events.clone();
    let config = Config::New("synthetic-fixture")?.WithDeprecationObserver(move |notice| {
        captured.lock().expect("observer lock").push(notice)
    });
    Ok((config, events))
}
fn CheckEvents(events: &ObservedNotices, operations: &[&str]) {
    let expected = operations
        .iter()
        .map(|name| *OperationDeprecation(name).expect("source pinned notice"))
        .collect::<Vec<_>>();
    assert_eq!(*events.lock().expect("observer lock"), expected);
}

#[test]
fn SourceNoticeCatalogAndCredentialFreePlanAreExact() -> TestResult {
    assert_eq!(Notices.len(), 73);
    assert!(
        Notices
            .windows(2)
            .all(|pair| pair[0].operation < pair[1].operation)
    );
    assert!(OperationDeprecation("client.responses.create").is_none());
    assert!(Notices.iter().all(|notice| !notice.message.is_empty()
        && OperationDeprecation(notice.operation) == Some(notice)));
    let (config, events) = ObserverConfig()?;
    let client = Client::New(config.clone())?;
    let plan = client.Beta().Assistants().PrepareRetrieve("assistant")?;
    let notice = *OperationDeprecation("client.beta.assistants.retrieve").expect("source notice");
    assert_eq!(plan.OperationNotice(), Some(notice));
    assert_eq!(
        plan.clone()
            .DecodeAs::<Value>()
            .WithOptions(RequestOptions::New())
            .OperationNotice(),
        Some(notice)
    );
    CheckEvents(&events, &[]);
    assert!(client.Beta().Assistants().PrepareRetrieve("").is_err());
    CheckEvents(&events, &[notice.operation]);
    let disabled = Client::New(config.WithoutDeprecationObserver())?;
    assert!(disabled.Beta().Assistants().PrepareRetrieve("").is_err());
    assert!(client.StrictStable().Models().PrepareRetrieve("").is_err());
    CheckEvents(&events, &[notice.operation]);
    Ok(())
}

#[tokio::test]
async fn AllTenDeprecatedHelperEntryPointsReportActualInvocation() -> TestResult {
    let (config, events) = ObserverConfig()?;
    let client = Client::New(config.clone().WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let bad = PollOptions {
        maxAttempts: 0,
        ..PollOptions::default()
    };
    let options = RequestOptions::New();
    let create: GenBetaThreadsRunsCreateRequest =
        serde_json::from_value(json!({"assistant_id":"assistant"}))?;
    let submit: GenBetaThreadsRunsSubmitToolOutputsRequest =
        serde_json::from_value(json!({"tool_outputs":[]}))?;
    let thread: GenBetaThreadsCreateAndRunRequest =
        serde_json::from_value(json!({"assistant_id":"assistant"}))?;
    let threads = client.Beta().Threads();
    let runs = threads.Runs();
    assert!(
        runs.Poll("", "run", PollOptions::default(), options.clone())
            .await
            .is_err()
    );
    assert!(
        runs.CreateAndPoll("thread", &create, bad, options.clone())
            .await
            .is_err()
    );
    assert!(
        runs.SubmitToolOutputsAndPoll("thread", "run", &submit, bad, options.clone())
            .await
            .is_err()
    );
    assert!(
        threads
            .CreateAndRunPoll(&thread, bad, options)
            .await
            .is_err()
    );
    assert!(runs.Stream("", &create).await.is_err());
    assert!(runs.CreateAndStream("", &create).await.is_err());
    assert!(
        runs.SubmitToolOutputsManagedStream("", "run", &submit)
            .await
            .is_err()
    );
    let mock = Mock::Sse("data: [DONE]\r\n\r\n")?;
    let connected = mock.ClientWith(config)?;
    let mut stream = connected
        .Beta()
        .Threads()
        .ManagedCreateAndRunStream(&thread)
        .await?;
    assert!(!stream.IsClosed());
    stream.Close();
    assert!(stream.IsClosed());
    let request = mock.Finish()?;
    assert_eq!(request.method, "POST");
    assert_eq!(request.target, "/v1/threads/runs");
    let videos = client.Videos();
    let video = VideoCreateRequest {
        prompt: "fixture".into(),
        inputReference: None,
        model: None,
        seconds: None,
        size: None,
    };
    assert!(videos.Poll("", PollOptions::default()).await.is_err());
    assert!(videos.CreateAndPoll(&video, bad).await.is_err());
    CheckEvents(
        &events,
        &[
            "client.beta.threads.runs.poll",
            "client.beta.threads.runs.create_and_poll",
            "client.beta.threads.runs.submit_tool_outputs_and_poll",
            "client.beta.threads.create_and_run_poll",
            "client.beta.threads.runs.stream",
            "client.beta.threads.runs.create",
            "client.beta.threads.runs.create_and_stream",
            "client.beta.threads.runs.stream",
            "client.beta.threads.runs.create",
            "client.beta.threads.runs.submit_tool_outputs_stream",
            "client.beta.threads.runs.submit_tool_outputs",
            "client.beta.threads.create_and_run_stream",
            "client.beta.threads.create_and_run",
            "client.videos.poll",
            "client.videos.create_and_poll",
        ],
    );
    Ok(())
}
