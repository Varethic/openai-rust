// Owned Agent turn lifecycle with explicit input and no automatic tool effects.
use crate::ExtraResources::{
    GenBetaAgentSessionStatusLiteral, GenBetaAgentsSessionsArtifactsListRequest,
    GenBetaAgentsSessionsArtifactsResource, GenBetaAgentsSessionsEventsCreateRequest,
    GenBetaAgentsSessionsResource, GenBetaAgentsSessionsSessionArtifact,
};
use crate::SpecialResources::AgentSessionEventStreamRequest;
use crate::{
    BinaryStream, Client, EncodeSegment, Error, Models::Optional, RawResponse, RequestOptions,
    SseStream,
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeSet, VecDeque},
    fmt,
    io::Write,
};

#[derive(Clone)]
pub enum AgentTurnInput {
    Text(String),
    Messages(Vec<Value>),
}
impl AgentTurnInput {
    fn Event(self) -> Result<Value, Error> {
        let messages = match self {
            Self::Text(text) if !text.is_empty() => {
                vec![json!({"role":"user","content":[{"type":"input_text","text":text}]})]
            }
            Self::Messages(messages)
                if !messages.is_empty()
                    && messages.len() <= 1024
                    && messages.iter().all(Value::is_object) =>
            {
                messages
            }
            _ => {
                return Err(Error::InvalidRequest(
                    "Agent turn input must not be empty".into(),
                ));
            }
        };
        Ok(json!({"type":"agent.session.input.message","input":messages}))
    }
}
#[derive(Clone, Copy, Debug)]
pub struct AgentTurnLimits {
    pub maxEvents: usize,
    pub maxBytes: usize,
}
impl Default for AgentTurnLimits {
    fn default() -> Self {
        Self {
            maxEvents: 10_000,
            maxBytes: 16 * 1024 * 1024,
        }
    }
}
impl AgentTurnLimits {
    fn Validate(self) -> Result<(), Error> {
        if self.maxEvents == 0
            || self.maxEvents > 100_000
            || self.maxBytes == 0
            || self.maxBytes > 64 * 1024 * 1024
        {
            return Err(Error::InvalidRequest("Invalid Agent turn limits".into()));
        }
        Ok(())
    }
}
#[derive(Clone)]
pub struct AgentTurnEvent {
    pub eventId: String,
    pub kind: String,
    pub raw: Value,
}
impl fmt::Debug for AgentTurnEvent {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("AgentTurnEvent { .. }")
    }
}
#[derive(Clone)]
pub struct AgentTurnResult {
    pub sessionId: String,
    pub turnId: String,
    pub events: Vec<AgentTurnEvent>,
}
impl fmt::Debug for AgentTurnResult {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("AgentTurnResult")
            .field("eventCount", &self.events.len())
            .finish_non_exhaustive()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentTurnStop {
    Completed,
    Failed,
    Cancelled,
    Expired,
    BudgetReached,
    ActionRequired,
    MissingTerminal,
}
pub struct AgentTurnObservation {
    pub sessionId: String,
    pub turnId: Option<String>,
    pub stop: AgentTurnStop,
    pub events: Vec<AgentTurnEvent>,
}
impl fmt::Debug for AgentTurnObservation {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("AgentTurnObservation")
            .field("stop", &self.stop)
            .field("eventCount", &self.events.len())
            .finish_non_exhaustive()
    }
}
impl AgentTurnObservation {
    pub fn Completed(self) -> Result<AgentTurnResult, Error> {
        if self.stop != AgentTurnStop::Completed {
            return Err(Error::InvalidResponse(
                "Agent turn did not reach successful completed idle state",
            ));
        }
        let turnId = self
            .turnId
            .ok_or(Error::InvalidResponse("Agent turn ID missing"))?;
        Ok(AgentTurnResult {
            sessionId: self.sessionId,
            turnId,
            events: self.events,
        })
    }
}

pub struct AgentTurnStream {
    stream: SseStream,
    sessionId: String,
    turnId: Option<String>,
    turnEnd: Option<AgentTurnStop>,
    stop: Option<AgentTurnStop>,
    seen: BTreeSet<String>,
    recent: VecDeque<String>,
    events: Vec<AgentTurnEvent>,
    receivedBytes: usize,
    limits: AgentTurnLimits,
    failed: bool,
}
impl GenBetaAgentsSessionsResource<'_> {
    pub async fn Stream(
        &self,
        sessionId: &str,
        input: AgentTurnInput,
        idempotencyKey: &str,
        limits: AgentTurnLimits,
        options: RequestOptions,
    ) -> Result<AgentTurnStream, Error> {
        EncodeSegment(sessionId)?;
        limits.Validate()?;
        if options.HasIdempotencyKey() {
            return Err(Error::InvalidRequest(
                "Provide only the explicit Agent turn idempotency key".into(),
            ));
        }
        let _ = RequestOptions::New().WithIdempotencyKey(idempotencyKey)?;
        let event = input.Event()?;
        if serde_json::to_vec(&event)?.len() > limits.maxBytes {
            return Err(Error::InvalidRequest("Agent input exceeds bound".into()));
        }
        let session = self
            .PrepareRetrieve(sessionId)?
            .WithOptions(options.clone())
            .Send(self.client)
            .await?;
        if session.id != sessionId || session.status != GenBetaAgentSessionStatusLiteral::Idle {
            return Err(Error::InvalidRequest(
                "sessions.stream requires an idle matching session".into(),
            ));
        }
        let resource = self.Events();
        // Subscribe before submit. If submission fails, drop owned SSE handle.
        let mut stream = resource
            .PrepareStream(sessionId, &AgentSessionEventStreamRequest::default())?
            .WithOptions(options.clone())
            .OpenEvents(self.client)
            .await?;
        let params = GenBetaAgentsSessionsEventsCreateRequest {
            events: vec![event],
            idempotencyKey: Some(idempotencyKey.to_owned()),
        };
        if let Err(error) = async {
            resource
                .PrepareCreate(sessionId, &params)?
                .WithOptions(options)
                .Send(self.client)
                .await
        }
        .await
        {
            stream.Close();
            return Err(error);
        }
        Ok(AgentTurnStream {
            stream,
            sessionId: sessionId.into(),
            turnId: None,
            turnEnd: None,
            stop: None,
            seen: BTreeSet::new(),
            recent: VecDeque::new(),
            events: vec![],
            receivedBytes: 0,
            limits,
            failed: false,
        })
    }
}
impl AgentTurnStream {
    pub fn IsClosed(&self) -> bool {
        self.stream.IsClosed()
    }
    pub fn Close(&mut self) {
        self.stream.Close();
        self.stop = Some(AgentTurnStop::MissingTerminal);
    }
    pub fn TurnId(&self) -> Option<&str> {
        self.turnId.as_deref()
    }
    pub fn Events(&self) -> &[AgentTurnEvent] {
        &self.events
    }
    fn Accept(&mut self, raw: Value) -> Result<Option<AgentTurnEvent>, Error> {
        let kind = raw
            .get("type")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or(Error::StreamProtocol("Missing Agent event type"))?;
        let eventId = raw
            .get("event_id")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or(Error::StreamProtocol("Missing Agent event ID"))?;
        if self.seen.contains(eventId) {
            return Ok(None);
        }
        if self.recent.len() == 4096
            && let Some(old) = self.recent.pop_front()
        {
            self.seen.remove(&old);
        }
        self.seen.insert(eventId.into());
        self.recent.push_back(eventId.into());
        let turn = raw.get("turn_id").and_then(Value::as_str);
        if kind == "agent.session.turn.created"
            && self.turnId.is_none()
            && raw.pointer("/turn/subagent_id").is_none_or(Value::is_null)
        {
            let id = turn
                .filter(|s| !s.is_empty())
                .ok_or(Error::StreamProtocol("Missing top-level turn ID"))?;
            EncodeSegment(id)?;
            self.turnId = Some(id.into());
        }
        if turn.is_some() && turn == self.turnId.as_deref() {
            match kind {
                "agent.session.turn.completed" => self.turnEnd = Some(AgentTurnStop::Completed),
                "agent.session.turn.failed" => self.turnEnd = Some(AgentTurnStop::Failed),
                "agent.session.turn.cancelled" => self.turnEnd = Some(AgentTurnStop::Cancelled),
                _ => (),
            }
        }
        let session = raw.pointer("/session/id").and_then(Value::as_str);
        if session.is_none_or(|id| id == self.sessionId) {
            match kind {
                "agent.session.idle" if self.turnEnd.is_some() => self.stop = self.turnEnd,
                "agent.session.failed" => self.stop = Some(AgentTurnStop::Failed),
                "agent.session.expired" if session == Some(self.sessionId.as_str()) => {
                    self.stop = Some(AgentTurnStop::Expired)
                }
                "agent.session.budget_reached"
                    if session == Some(self.sessionId.as_str())
                        && (self.turnId.is_none() || self.turnEnd.is_some()) =>
                {
                    self.stop = Some(AgentTurnStop::BudgetReached)
                }
                // Explicit native observation: leave action invocation to the
                // caller, stop collection without dispatching any tool.
                "agent.session.action_required" => self.stop = Some(AgentTurnStop::ActionRequired),
                _ => (),
            }
        }
        if self.events.len() >= self.limits.maxEvents {
            return Err(Error::StreamProtocol("Agent turn event limit exceeded"));
        }
        let event = AgentTurnEvent {
            eventId: eventId.into(),
            kind: kind.into(),
            raw,
        };
        self.events.push(event.clone());
        Ok(Some(event))
    }
    pub async fn Next(&mut self) -> Result<Option<AgentTurnEvent>, Error> {
        if self.failed {
            return Err(Error::StreamProtocol("Agent turn stream failed"));
        }
        if self.stop.is_some() {
            return Ok(None);
        }
        let result = async {
            while let Some(event) = self.stream.Next().await? {
                if event.eventType.as_deref() == Some("error") {
                    return Err(Error::StreamProtocol("Remote Agent SSE error"));
                }
                if event.data == "[DONE]" {
                    break;
                }
                if event.data.is_empty() {
                    continue;
                }
                self.receivedBytes = self
                    .receivedBytes
                    .checked_add(event.data.len())
                    .ok_or(Error::StreamProtocol("Agent turn byte bound exceeded"))?;
                if self.receivedBytes > self.limits.maxBytes {
                    return Err(Error::StreamProtocol("Agent turn byte bound exceeded"));
                }
                let raw: Value = serde_json::from_str(&event.data)?;
                if let Some(event) = self.Accept(raw)? {
                    if self.stop.is_some() {
                        self.stream.Close();
                    }
                    return Ok(Some(event));
                }
            }
            self.stop = Some(AgentTurnStop::MissingTerminal);
            self.stream.Close();
            Ok(None)
        }
        .await;
        if result.is_err() {
            self.failed = true;
            self.stream.Close();
        }
        result
    }
    pub async fn Collect(mut self) -> Result<AgentTurnObservation, Error> {
        while self.Next().await?.is_some() {}
        Ok(AgentTurnObservation {
            sessionId: self.sessionId,
            turnId: self.turnId,
            stop: self.stop.unwrap_or(AgentTurnStop::MissingTerminal),
            events: self.events,
        })
    }
}

pub struct AgentResultArtifacts<'a> {
    client: &'a Client,
    sessionId: String,
    turnId: String,
    maxPages: usize,
}
impl<'a> GenBetaAgentsSessionsArtifactsResource<'a> {
    pub fn ForResult(
        &self,
        result: &AgentTurnResult,
        maxPages: usize,
    ) -> Result<AgentResultArtifacts<'a>, Error> {
        EncodeSegment(&result.sessionId)?;
        EncodeSegment(&result.turnId)?;
        if maxPages == 0 || maxPages > 1000 {
            return Err(Error::InvalidRequest("Invalid artifact page bound".into()));
        }
        Ok(AgentResultArtifacts {
            client: self.client,
            sessionId: result.sessionId.clone(),
            turnId: result.turnId.clone(),
            maxPages,
        })
    }
}
impl AgentResultArtifacts<'_> {
    pub async fn Find(
        &self,
        path: &str,
        options: RequestOptions,
    ) -> Result<GenBetaAgentsSessionsSessionArtifact, Error> {
        if path.is_empty() || path.len() > 4096 || path.chars().any(char::is_control) {
            return Err(Error::InvalidRequest("Invalid artifact path".into()));
        }
        let resource = self.client.Beta().Agents().Sessions().Artifacts();
        let mut params = GenBetaAgentsSessionsArtifactsListRequest {
            after: None,
            environmentId: Optional::Missing,
            limit: None,
            order: None,
        };
        let mut selected = None;
        let mut seen = BTreeSet::new();
        for _ in 0..self.maxPages {
            let page = resource
                .PrepareList(&self.sessionId, &params)?
                .WithOptions(options.clone())
                .Send(self.client)
                .await?;
            let after = page.NextAfter()?;
            for artifact in page.data {
                if artifact.sessionId == self.sessionId
                    && artifact.turnId == self.turnId
                    && artifact.path == path
                {
                    if selected.is_some() {
                        return Err(Error::InvalidResponse(
                            "More than one artifact matches this turn and path",
                        ));
                    }
                    EncodeSegment(&artifact.id)?;
                    selected = Some(artifact);
                }
            }
            let Some(after) = after else {
                return selected.ok_or(Error::InvalidResponse(
                    "No artifact matches this turn and path",
                ));
            };
            if !seen.insert(after.clone()) {
                return Err(Error::Pagination("Repeated Agent artifact cursor"));
            }
            params.after = Some(after);
        }
        Err(Error::Pagination("Agent artifact page limit exceeded"))
    }
    pub async fn Content(&self, path: &str, options: RequestOptions) -> Result<RawResponse, Error> {
        let artifact = self.Find(path, options.clone()).await?;
        self.client
            .Beta()
            .Agents()
            .Sessions()
            .Artifacts()
            .PrepareContent(&self.sessionId, &artifact.id)?
            .WithOptions(options)
            .SendRaw(self.client)
            .await
    }
    pub async fn OpenContent(
        &self,
        path: &str,
        options: RequestOptions,
    ) -> Result<BinaryStream, Error> {
        let artifact = self.Find(path, options.clone()).await?;
        self.client
            .Beta()
            .Agents()
            .Sessions()
            .Artifacts()
            .PrepareContent(&self.sessionId, &artifact.id)?
            .WithOptions(options)
            .OpenRaw(self.client)
            .await
    }
    /// Caller owns the output writer; SDK never selects or overwrites a path.
    pub async fn DownloadTo<W: Write>(
        &self,
        path: &str,
        mut output: W,
        options: RequestOptions,
    ) -> Result<GenBetaAgentsSessionsSessionArtifact, Error> {
        let artifact = self.Find(path, options.clone()).await?;
        let mut body = self
            .client
            .Beta()
            .Agents()
            .Sessions()
            .Artifacts()
            .PrepareContent(&self.sessionId, &artifact.id)?
            .WithOptions(options)
            .OpenRaw(self.client)
            .await?;
        while let Some(bytes) = body.Next().await? {
            if output.write_all(&bytes).is_err() {
                body.Close();
                return Err(Error::InvalidRequest("Agent artifact writer failed".into()));
            }
        }
        output
            .flush()
            .map_err(|_| Error::InvalidRequest("Agent artifact writer failed".into()))?;
        Ok(artifact)
    }
}
