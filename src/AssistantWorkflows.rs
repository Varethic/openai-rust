// Deprecated Assistants API: explicit native workflows, no automatic tool execution.
use crate::ExtraResources::{
    GenBetaThreadsCreateAndRunRequest, GenBetaThreadsResource, GenBetaThreadsRun,
    GenBetaThreadsRunStatusLiteral, GenBetaThreadsRunsCreateRequest, GenBetaThreadsRunsResource,
    GenBetaThreadsRunsSubmitToolOutputsRequest,
};
use crate::{
    Client, EncodeSegment, Error,
    Models::Optional,
    RequestOptions, SseStream,
    Workflows::{PollOptions, PollRawObserved},
};
use serde_json::Value;
use std::{fmt, time::Duration};

fn RunPending(run: &GenBetaThreadsRun) -> bool {
    matches!(
        run.status,
        GenBetaThreadsRunStatusLiteral::Queued
            | GenBetaThreadsRunStatusLiteral::InProgress
            | GenBetaThreadsRunStatusLiteral::Cancelling
    )
}
fn RunIdentity(run: &GenBetaThreadsRun, threadId: &str, runId: Option<&str>) -> Result<(), Error> {
    if run.threadId != threadId || run.id.is_empty() || runId.is_some_and(|id| run.id != id) {
        return Err(Error::InvalidResponse("Assistant run identity mismatch"));
    }
    EncodeSegment(&run.id)?;
    EncodeSegment(threadId)?;
    Ok(())
}
async fn PollRun(
    client: &Client,
    threadId: &str,
    runId: &str,
    poll: PollOptions,
    options: RequestOptions,
) -> Result<GenBetaThreadsRun, Error> {
    PollRunObserved(client, threadId, runId, &[], poll, options, |_| {}).await
}
async fn PollRunObserved(
    client: &Client,
    threadId: &str,
    runId: &str,
    query: &[(&str, &str)],
    poll: PollOptions,
    options: RequestOptions,
    onDelay: impl FnMut(Duration),
) -> Result<GenBetaThreadsRun, Error> {
    let path = format!(
        "threads/{}/runs/{}",
        EncodeSegment(threadId)?,
        EncodeSegment(runId)?
    );
    let options = options.WithDefaultHeader("OpenAI-Beta", "assistants=v2")?;
    let run = PollRawObserved(
        client,
        &path,
        query,
        poll,
        options,
        |run| {
            RunIdentity(run, threadId, Some(runId))?;
            Ok(RunPending(run))
        },
        onDelay,
    )
    .await?;
    RunIdentity(&run, threadId, Some(runId))?;
    Ok(run)
}

impl GenBetaThreadsRunsResource<'_> {
    pub async fn Poll(
        &self,
        threadId: &str,
        runId: &str,
        poll: PollOptions,
        options: RequestOptions,
    ) -> Result<GenBetaThreadsRun, Error> {
        self.client
            .ReportDeprecation("client.beta.threads.runs.poll");
        PollRun(self.client, threadId, runId, poll, options).await
    }
    /// Observe the actual bounded sleep before each pending Run retrieval.
    /// The callback receives only a duration, never credentials or payload.
    pub async fn PollObserved(
        &self,
        threadId: &str,
        runId: &str,
        poll: PollOptions,
        options: RequestOptions,
        onDelay: impl FnMut(Duration),
    ) -> Result<GenBetaThreadsRun, Error> {
        self.PollObservedWithQuery(threadId, runId, &[], poll, options, onDelay)
            .await
    }
    /// Preserve explicit caller query and safe header overrides on every
    /// legacy poll retrieval. No GET body or implicit submission occurs.
    pub async fn PollObservedWithQuery(
        &self,
        threadId: &str,
        runId: &str,
        query: &[(&str, &str)],
        poll: PollOptions,
        options: RequestOptions,
        onDelay: impl FnMut(Duration),
    ) -> Result<GenBetaThreadsRun, Error> {
        self.client
            .ReportDeprecation("client.beta.threads.runs.poll");
        PollRunObserved(self.client, threadId, runId, query, poll, options, onDelay).await
    }
    pub async fn CreateAndPoll(
        &self,
        threadId: &str,
        request: &GenBetaThreadsRunsCreateRequest,
        poll: PollOptions,
        options: RequestOptions,
    ) -> Result<GenBetaThreadsRun, Error> {
        self.client
            .ReportDeprecation("client.beta.threads.runs.create_and_poll");
        poll.Validate()?;
        EncodeSegment(threadId)?;
        let mut request = request.clone();
        request.stream = Optional::Value(false);
        let run = self
            .PrepareCreate(threadId, &request)?
            .WithOptions(options.clone())
            .Send(self.client)
            .await?;
        RunIdentity(&run, threadId, None)?;
        self.Poll(threadId, &run.id, poll, options).await
    }
    pub async fn SubmitToolOutputsAndPoll(
        &self,
        threadId: &str,
        runId: &str,
        request: &GenBetaThreadsRunsSubmitToolOutputsRequest,
        poll: PollOptions,
        options: RequestOptions,
    ) -> Result<GenBetaThreadsRun, Error> {
        self.client
            .ReportDeprecation("client.beta.threads.runs.submit_tool_outputs_and_poll");
        poll.Validate()?;
        EncodeSegment(threadId)?;
        EncodeSegment(runId)?;
        let mut request = request.clone();
        request.stream = Optional::Value(false);
        let run = self
            .PrepareSubmitToolOutputs(threadId, runId, &request)?
            .WithOptions(options.clone())
            .Send(self.client)
            .await?;
        RunIdentity(&run, threadId, Some(runId))?;
        self.Poll(threadId, &run.id, poll, options).await
    }
    pub async fn Stream(
        &self,
        threadId: &str,
        request: &GenBetaThreadsRunsCreateRequest,
    ) -> Result<AssistantRunStream, Error> {
        self.client
            .ReportDeprecation("client.beta.threads.runs.stream");
        Ok(AssistantRunStream::New(
            self.CreateStream(threadId, request).await?,
            Some(threadId.to_owned()),
        ))
    }
    pub async fn CreateAndStream(
        &self,
        threadId: &str,
        request: &GenBetaThreadsRunsCreateRequest,
    ) -> Result<AssistantRunStream, Error> {
        self.client
            .ReportDeprecation("client.beta.threads.runs.create_and_stream");
        self.Stream(threadId, request).await
    }
    pub async fn SubmitToolOutputsManagedStream(
        &self,
        threadId: &str,
        runId: &str,
        request: &GenBetaThreadsRunsSubmitToolOutputsRequest,
    ) -> Result<AssistantRunStream, Error> {
        self.client
            .ReportDeprecation("client.beta.threads.runs.submit_tool_outputs_stream");
        let mut stream = AssistantRunStream::New(
            self.SubmitToolOutputsStream(threadId, runId, request)
                .await?,
            Some(threadId.to_owned()),
        );
        stream.runId = Some(runId.to_owned());
        Ok(stream)
    }
}
impl GenBetaThreadsResource<'_> {
    pub async fn CreateAndRunPoll(
        &self,
        request: &GenBetaThreadsCreateAndRunRequest,
        poll: PollOptions,
        options: RequestOptions,
    ) -> Result<GenBetaThreadsRun, Error> {
        self.client
            .ReportDeprecation("client.beta.threads.create_and_run_poll");
        poll.Validate()?;
        let mut request = request.clone();
        request.stream = Optional::Value(false);
        let run = self
            .PrepareCreateAndRun(&request)?
            .WithOptions(options.clone())
            .Send(self.client)
            .await?;
        RunIdentity(&run, &run.threadId, None)?;
        PollRun(self.client, &run.threadId, &run.id, poll, options).await
    }
    pub async fn ManagedCreateAndRunStream(
        &self,
        request: &GenBetaThreadsCreateAndRunRequest,
    ) -> Result<AssistantRunStream, Error> {
        self.client
            .ReportDeprecation("client.beta.threads.create_and_run_stream");
        Ok(AssistantRunStream::New(
            self.CreateAndRunStream(request).await?,
            None,
        ))
    }
}

/// Known run events carry the native typed Run; other events retain their
/// original JSON payload and named SSE dispatch without pretending a complete
/// Python callback/step/message aggregator.
pub enum AssistantManagedEvent {
    Run {
        kind: String,
        run: Box<GenBetaThreadsRun>,
        raw: Value,
    },
    Other {
        kind: Option<String>,
        raw: Value,
    },
}
impl fmt::Debug for AssistantManagedEvent {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("AssistantManagedEvent { .. }")
    }
}
pub struct AssistantRunStream {
    stream: SseStream,
    threadId: Option<String>,
    runId: Option<String>,
    latest: Option<GenBetaThreadsRun>,
    ended: bool,
    failed: bool,
}
impl AssistantRunStream {
    fn New(stream: SseStream, threadId: Option<String>) -> Self {
        Self {
            stream,
            threadId,
            runId: None,
            latest: None,
            ended: false,
            failed: false,
        }
    }
    pub fn IsClosed(&self) -> bool {
        self.stream.IsClosed()
    }
    pub fn Close(&mut self) {
        self.stream.Close();
        self.failed = true;
    }
    pub fn CurrentRun(&self) -> Option<&GenBetaThreadsRun> {
        self.latest.as_ref()
    }
    pub async fn Next(&mut self) -> Result<Option<AssistantManagedEvent>, Error> {
        if self.failed {
            return Err(Error::StreamProtocol("Assistant stream failed"));
        }
        if self.ended {
            return Ok(None);
        }
        let result = async {
            while let Some(event) = self.stream.Next().await? {
                if event.data == "[DONE]" || event.eventType.as_deref() == Some("done") {
                    self.stream.Close();
                    self.ended = true;
                    return Ok(None);
                }
                if event.eventType.as_deref() == Some("error") {
                    return Err(Error::StreamProtocol("Remote assistant SSE error"));
                }
                if event.data.is_empty() {
                    continue;
                }
                let raw: Value = serde_json::from_str(&event.data)?;
                let kind = event.eventType;
                if let Some(kind) = kind.as_deref()
                    && matches!(
                        kind,
                        "thread.run.created"
                            | "thread.run.queued"
                            | "thread.run.in_progress"
                            | "thread.run.requires_action"
                            | "thread.run.cancelling"
                            | "thread.run.cancelled"
                            | "thread.run.failed"
                            | "thread.run.completed"
                            | "thread.run.incomplete"
                            | "thread.run.expired"
                    )
                {
                    let run: GenBetaThreadsRun = serde_json::from_value(raw.clone())?;
                    let thread = self.threadId.as_deref().unwrap_or(&run.threadId);
                    RunIdentity(&run, thread, self.runId.as_deref())?;
                    self.threadId = Some(run.threadId.clone());
                    self.runId = Some(run.id.clone());
                    self.latest = Some(run.clone());
                    return Ok(Some(AssistantManagedEvent::Run {
                        kind: kind.into(),
                        run: Box::new(run),
                        raw,
                    }));
                }
                return Ok(Some(AssistantManagedEvent::Other { kind, raw }));
            }
            self.ended = true;
            Ok(None)
        }
        .await;
        if result.is_err() {
            self.failed = true;
            self.stream.Close();
        }
        result
    }
    pub async fn Collect(mut self) -> Result<GenBetaThreadsRun, Error> {
        while self.Next().await?.is_some() {}
        let run = self
            .latest
            .take()
            .ok_or(Error::StreamProtocol("Missing assistant run event"))?;
        if RunPending(&run) {
            return Err(Error::StreamProtocol(
                "Assistant stream ended before a terminal run",
            ));
        }
        Ok(run)
    }
}
