//! Typed, ordered events from the managed Chat Completions stream.
//! This owns one existing stream. No extra requests or automatic tool execution.
use crate::{
    CommonPublicTypes::GenChatChatCompletionTokenLogprob as TokenLogprob,
    Error,
    PartialJson::PartialJson,
    StructuredChat::{ChatChunkUpdate, ParsedChatCompletion, StructuredChatStream},
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogprobKind {
    Content,
    Refusal,
}

pub enum ChatStreamEvent<T> {
    Chunk(Box<ChatChunkUpdate>),
    ContentDelta {
        choiceIndex: u32,
        delta: String,
        snapshot: String,
        parsed: Option<PartialJson>,
    },
    ContentDone {
        choiceIndex: u32,
        content: String,
        parsed: Option<T>,
    },
    RefusalDelta {
        choiceIndex: u32,
        delta: String,
        snapshot: String,
    },
    RefusalDone {
        choiceIndex: u32,
        refusal: String,
    },
    FunctionArgumentsDelta {
        choiceIndex: u32,
        toolIndex: u32,
        name: String,
        arguments: String,
        argumentsDelta: String,
        parsed: Option<PartialJson>,
    },
    FunctionArgumentsDone {
        choiceIndex: u32,
        toolIndex: u32,
        name: String,
        arguments: String,
        parsed: Option<Value>,
    },
    LogprobsDelta {
        choiceIndex: u32,
        kind: LogprobKind,
        delta: Vec<TokenLogprob>,
        snapshot: Vec<TokenLogprob>,
    },
    LogprobsDone {
        choiceIndex: u32,
        kind: LogprobKind,
        snapshot: Vec<TokenLogprob>,
    },
}
impl<T> ChatStreamEvent<T> {
    pub fn Kind(&self) -> &'static str {
        match self {
            Self::Chunk(_) => "chunk",
            Self::ContentDelta { .. } => "content.delta",
            Self::ContentDone { .. } => "content.done",
            Self::RefusalDelta { .. } => "refusal.delta",
            Self::RefusalDone { .. } => "refusal.done",
            Self::FunctionArgumentsDelta { .. } => "tool_calls.function.arguments.delta",
            Self::FunctionArgumentsDone { .. } => "tool_calls.function.arguments.done",
            Self::LogprobsDelta {
                kind: LogprobKind::Content,
                ..
            } => "logprobs.content.delta",
            Self::LogprobsDelta {
                kind: LogprobKind::Refusal,
                ..
            } => "logprobs.refusal.delta",
            Self::LogprobsDone {
                kind: LogprobKind::Content,
                ..
            } => "logprobs.content.done",
            Self::LogprobsDone {
                kind: LogprobKind::Refusal,
                ..
            } => "logprobs.refusal.done",
        }
    }
}
impl<T> std::fmt::Debug for ChatStreamEvent<T> {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("ChatStreamEvent")
            .field("kind", &self.Kind())
            .finish_non_exhaustive()
    }
}

#[derive(Default)]
struct ChoiceState {
    contentDone: bool,
    refusalDone: bool,
    contentLogprobsDone: bool,
    refusalLogprobsDone: bool,
    currentTool: Option<u32>,
    doneTools: BTreeSet<u32>,
}

fn Invalid() -> Error {
    Error::InvalidResponse("Invalid managed chat event")
}
fn Limit() -> Error {
    Error::StreamProtocol("Managed chat event batch exceeds limits")
}
struct Budget {
    remaining: usize,
}
impl Budget {
    fn Charge(&mut self, count: usize) -> Result<(), Error> {
        self.remaining = self.remaining.checked_sub(count).ok_or_else(Limit)?;
        Ok(())
    }
    fn Text(&mut self, strings: &[&str]) -> Result<(), Error> {
        for text in strings {
            self.Charge(text.len())?;
        }
        Ok(())
    }
    fn Json(&mut self, value: &Value) -> Result<(), Error> {
        self.Charge(serde_json::to_vec(value)?.len())
    }
}
fn Choice(snapshot: &Value, index: u32) -> Result<&Value, Error> {
    snapshot
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| {
            choices
                .iter()
                .find(|c| c.get("index").and_then(Value::as_u64) == Some(u64::from(index)))
        })
        .ok_or_else(Invalid)
}
fn Tool(choice: &Value, index: u32) -> Result<&Value, Error> {
    choice
        .pointer("/message/tool_calls")
        .and_then(Value::as_array)
        .and_then(|calls| calls.get(index as usize))
        .ok_or_else(Invalid)
}

// Pinned order: common done events in content, refusal, content logprobs,
// refusal logprobs order, on choice finish or a new tool-call index.
fn AppendCommonDone<T: DeserializeOwned>(
    stream: &StructuredChatStream<T>,
    choice: &Value,
    index: u32,
    state: &mut ChoiceState,
    budget: &mut Budget,
    events: &mut Vec<ChatStreamEvent<T>>,
) -> Result<(), Error> {
    if !state.contentDone
        && let Some(text) = choice
            .pointer("/message/content")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
    {
        budget.Text(&[text])?;
        let parsed = if stream
            .ParseContentPrefix(choice.get("message").ok_or_else(Invalid)?)?
            .is_some()
        {
            Some(serde_json::from_str(text)?)
        } else {
            None
        };
        events.push(ChatStreamEvent::ContentDone {
            choiceIndex: index,
            content: text.into(),
            parsed,
        });
        state.contentDone = true;
    }
    if !state.refusalDone
        && let Some(text) = choice.pointer("/message/refusal").and_then(Value::as_str)
    {
        budget.Text(&[text])?;
        events.push(ChatStreamEvent::RefusalDone {
            choiceIndex: index,
            refusal: text.into(),
        });
        state.refusalDone = true;
    }
    for (key, kind, done) in [
        (
            "content",
            LogprobKind::Content,
            &mut state.contentLogprobsDone,
        ),
        (
            "refusal",
            LogprobKind::Refusal,
            &mut state.refusalLogprobsDone,
        ),
    ] {
        if !*done
            && let Some(logs) = choice
                .get("logprobs")
                .and_then(|p| p.get(key))
                .filter(|v| !v.is_null())
        {
            budget.Json(logs)?;
            let snapshot = serde_json::from_value(logs.clone())?;
            events.push(ChatStreamEvent::LogprobsDone {
                choiceIndex: index,
                kind,
                snapshot,
            });
            *done = true;
        }
    }
    Ok(())
}
fn AppendToolDone<T: DeserializeOwned>(
    stream: &StructuredChatStream<T>,
    choice: &Value,
    index: u32,
    toolIndex: u32,
    state: &mut ChoiceState,
    budget: &mut Budget,
    events: &mut Vec<ChatStreamEvent<T>>,
) -> Result<(), Error> {
    if !state.doneTools.insert(toolIndex) {
        return Ok(());
    }
    let tool = Tool(choice, toolIndex)?;
    if tool.get("type").and_then(Value::as_str) != Some("function") {
        return Ok(());
    }
    let name = tool
        .pointer("/function/name")
        .and_then(Value::as_str)
        .ok_or_else(Invalid)?;
    let arguments = tool
        .pointer("/function/arguments")
        .and_then(Value::as_str)
        .ok_or_else(Invalid)?;
    budget.Text(&[name, arguments])?;
    let parsed = if stream.ParseToolPrefix(tool)?.is_some() {
        Some(serde_json::from_str(arguments)?)
    } else {
        None
    };
    events.push(ChatStreamEvent::FunctionArgumentsDone {
        choiceIndex: index,
        toolIndex,
        name: name.into(),
        arguments: arguments.into(),
        parsed,
    });
    Ok(())
}

/// Ordered per-chunk event batches over the same owned body. Call NextBatch
/// until None; Collect drains remaining events with the same validation.
/// No callback registration or automatic tool invocation is required.
pub struct ChatEventStream<T> {
    stream: StructuredChatStream<T>,
    states: BTreeMap<u32, ChoiceState>,
    eventBudget: usize,
}
impl<T: DeserializeOwned> ChatEventStream<T> {
    pub(crate) fn New(stream: StructuredChatStream<T>, maxBytes: usize) -> Self {
        Self {
            stream,
            states: BTreeMap::new(),
            eventBudget: maxBytes.saturating_mul(4),
        }
    }
    pub fn IsClosed(&self) -> bool {
        self.stream.IsClosed()
    }
    pub fn Close(&mut self) {
        self.stream.Close();
    }
    pub fn Snapshot(&self) -> Option<Value> {
        self.stream.Snapshot()
    }
    pub async fn NextBatch(&mut self) -> Result<Option<Vec<ChatStreamEvent<T>>>, Error> {
        let Some(update) = self.stream.NextUpdate().await? else {
            return Ok(None);
        };
        let result = self.Build(update);
        if result.is_err() {
            self.stream.Close();
        }
        result.map(Some)
    }
    fn Build(&mut self, update: ChatChunkUpdate) -> Result<Vec<ChatStreamEvent<T>>, Error> {
        let mut budget = Budget {
            remaining: self.eventBudget,
        };
        // One raw+typed chunk and one global snapshot, then bounded projections.
        budget.Json(&update.raw)?;
        budget.Json(&update.snapshot)?;
        let mut events = Vec::new();
        for delta in &update.typed.choices {
            let index = delta.index;
            let snapshot = Choice(&update.snapshot, index)?;
            let state = self.states.entry(index).or_default();
            if let (Some(value), Some(text)) = (
                &delta.delta.content,
                snapshot.pointer("/message/content").and_then(Value::as_str),
            ) {
                budget.Text(&[value, text])?;
                events.push(ChatStreamEvent::ContentDelta {
                    choiceIndex: index,
                    delta: value.clone(),
                    snapshot: text.into(),
                    parsed: self
                        .stream
                        .ParseContentPrefix(snapshot.get("message").ok_or_else(Invalid)?)?,
                });
            }
            if let (Some(value), Some(text)) = (
                &delta.delta.refusal,
                snapshot.pointer("/message/refusal").and_then(Value::as_str),
            ) {
                budget.Text(&[value, text])?;
                events.push(ChatStreamEvent::RefusalDelta {
                    choiceIndex: index,
                    delta: value.clone(),
                    snapshot: text.into(),
                });
            }
            for call in delta.delta.toolCalls.iter().flatten() {
                let tool = Tool(snapshot, call.index)?;
                if tool.get("type").and_then(Value::as_str) != Some("function") {
                    continue;
                }
                let name = tool
                    .pointer("/function/name")
                    .and_then(Value::as_str)
                    .ok_or_else(Invalid)?;
                let arguments = tool
                    .pointer("/function/arguments")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let fragment = call
                    .function
                    .as_ref()
                    .and_then(|f| f.arguments.as_deref())
                    .unwrap_or("");
                budget.Text(&[name, arguments, fragment])?;
                events.push(ChatStreamEvent::FunctionArgumentsDelta {
                    choiceIndex: index,
                    toolIndex: call.index,
                    name: name.into(),
                    arguments: arguments.into(),
                    argumentsDelta: fragment.into(),
                    parsed: self.stream.ParseToolPrefix(tool)?,
                });
            }
            for (key, kind) in [
                ("content", LogprobKind::Content),
                ("refusal", LogprobKind::Refusal),
            ] {
                if let (Some(d), Some(s)) = (
                    delta
                        .logprobs
                        .as_ref()
                        .and_then(|v| v.get(key))
                        .filter(|v| v.as_array().is_some_and(|a| !a.is_empty())),
                    snapshot
                        .get("logprobs")
                        .and_then(|v| v.get(key))
                        .filter(|v| v.as_array().is_some_and(|a| !a.is_empty())),
                ) {
                    budget.Json(d)?;
                    budget.Json(s)?;
                    events.push(ChatStreamEvent::LogprobsDelta {
                        choiceIndex: index,
                        kind,
                        delta: serde_json::from_value(d.clone())?,
                        snapshot: serde_json::from_value(s.clone())?,
                    });
                }
            }
            if snapshot
                .get("finish_reason")
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty())
            {
                AppendCommonDone(
                    &self.stream,
                    snapshot,
                    index,
                    state,
                    &mut budget,
                    &mut events,
                )?;
                if let Some(tool) = state.currentTool {
                    AppendToolDone(
                        &self.stream,
                        snapshot,
                        index,
                        tool,
                        state,
                        &mut budget,
                        &mut events,
                    )?;
                }
            }
            for call in delta.delta.toolCalls.iter().flatten() {
                if state.currentTool != Some(call.index) {
                    AppendCommonDone(
                        &self.stream,
                        snapshot,
                        index,
                        state,
                        &mut budget,
                        &mut events,
                    )?;
                    if let Some(tool) = state.currentTool {
                        AppendToolDone(
                            &self.stream,
                            snapshot,
                            index,
                            tool,
                            state,
                            &mut budget,
                            &mut events,
                        )?;
                    }
                }
                state.currentTool = Some(call.index);
            }
        }
        events.insert(0, ChatStreamEvent::Chunk(Box::new(update)));
        Ok(events)
    }
    /// Drain events and obtain an explicit sparse terminal result. The caller
    /// must select AllowSparseTerminalChoices before consuming the stream.
    pub async fn CollectAvailable(
        mut self,
    ) -> Result<crate::StructuredChat::AvailableChatCompletion<T>, Error> {
        while self.NextBatch().await?.is_some() {}
        self.stream.CollectAvailable().await
    }
    pub async fn Collect(mut self) -> Result<ParsedChatCompletion<T>, Error> {
        while self.NextBatch().await?.is_some() {}
        self.stream.Collect().await
    }
}
