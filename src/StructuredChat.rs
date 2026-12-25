use crate::{
    Chat::{
        ChatCompletion, ChatCompletionChunk, ChatCompletionCreateRequest, ChatCompletionsResource,
        ChatFunctionDefinition, ChatJsonSchema, ChatResponseFormat, ChatTool,
    },
    Error,
    Models::Optional,
    RequestOptions, SseStream,
    Structured::{CheckTree, NormalizeStrictJsonSchema, OpenAIJsonSchema, SchemaLimits},
};
use reqwest::Method;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use std::{collections::BTreeMap, fmt};

/// Explicit typed function definition; the caller supplies/implements its schema.
pub fn StrictChatFunction<T: OpenAIJsonSchema>(
    name: &str,
    description: Option<String>,
    limits: SchemaLimits,
) -> Result<ChatTool, Error> {
    ValidateName(name)?;
    Ok(ChatTool::Function(ChatFunctionDefinition {
        name: name.into(),
        description,
        parameters: Some(NormalizeStrictJsonSchema(&T::JsonSchema(), limits)?),
        strict: Optional::Value(true),
    }))
}
pub(crate) fn ValidateName(name: &str) -> Result<(), Error> {
    if name.is_empty()
        || name.len() > 64
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(Error::InvalidRequest(
            "Invalid structured schema or function name".into(),
        ));
    }
    Ok(())
}

fn StrictTools(request: &ChatCompletionCreateRequest) -> Result<Vec<String>, Error> {
    ParsingTools(request, true)
}
fn ParsingTools(
    request: &ChatCompletionCreateRequest,
    requireStrict: bool,
) -> Result<Vec<String>, Error> {
    let mut names = Vec::new();
    for tool in request.tools.iter().flatten() {
        let wire = serde_json::to_value(tool)?;
        if wire.get("type").and_then(Value::as_str) != Some("function") {
            if !requireStrict {
                continue;
            }
            return Err(Error::InvalidRequest(
                "Only function tool types support auto-parsing".into(),
            ));
        }
        let name = wire
            .pointer("/function/name")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidRequest("Missing function tool name".into()))?;
        ValidateName(name)?;
        if wire.pointer("/function/strict").and_then(Value::as_bool) != Some(true) {
            if !requireStrict {
                continue;
            }
            return Err(Error::InvalidRequest(format!(
                "`{name}` is not strict. Only `strict` function tools can be auto-parsed"
            )));
        }
        names.push(name.into());
    }
    Ok(names)
}

#[derive(Clone, PartialEq)]
pub struct ParsedChatChoice<T> {
    pub index: u32,
    pub parsed: Option<T>,
    pub functionArguments: Vec<ParsedChatFunction>,
}
#[derive(Clone, PartialEq)]
pub struct ParsedChatFunction {
    pub id: String,
    pub name: String,
    pub arguments: Option<Value>,
}
impl ParsedChatFunction {
    pub fn Decode<T: DeserializeOwned>(&self) -> Result<Option<T>, Error> {
        self.arguments
            .as_ref()
            .map(|value| serde_json::from_value(value.clone()).map_err(Error::from))
            .transpose()
    }
}
#[derive(Clone, PartialEq)]
pub struct ParsedChatCompletion<T> {
    pub completion: ChatCompletion,
    pub choices: Vec<ParsedChatChoice<T>>,
}
impl<T> fmt::Debug for ParsedChatCompletion<T> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("ParsedChatCompletion")
            .field("choiceCount", &self.choices.len())
            .finish_non_exhaustive()
    }
}
/// Explicit loose terminal result: preserve the original complete stream snapshot,
/// independently parse only genuinely completed choices, and identify role-only
/// unfinished choices without constructing a false terminal finish reason.
pub struct AvailableChatCompletion<T> {
    pub raw: Value,
    pub complete: ParsedChatCompletion<T>,
    pub unfinishedChoiceIndices: Vec<u32>,
}
impl<T> fmt::Debug for AvailableChatCompletion<T> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("AvailableChatCompletion")
            .field("completedChoiceCount", &self.complete.choices.len())
            .field("unfinishedChoiceIndices", &self.unfinishedChoiceIndices)
            .finish_non_exhaustive()
    }
}
pub fn ParseChatCompletion<T: DeserializeOwned>(
    completion: ChatCompletion,
    request: &ChatCompletionCreateRequest,
) -> Result<ParsedChatCompletion<T>, Error> {
    ParseChatCompletionWith(completion, request, true, true)
}
fn ParseChatCompletionWith<T: DeserializeOwned>(
    completion: ChatCompletion,
    request: &ChatCompletionCreateRequest,
    rich: bool,
    requireStrict: bool,
) -> Result<ParsedChatCompletion<T>, Error> {
    let names = ParsingTools(request, requireStrict)?;
    let mut choices = Vec::with_capacity(completion.choices.len());
    for choice in &completion.choices {
        if let Some(reason) = FinishFailure(&choice.finishReason) {
            return Err(crate::Error::ChatFinish(Box::new(
                crate::ChatFinishFailure::New(reason, serde_json::to_value(&completion)?),
            )));
        }
        let message = &choice.message;
        let parsed = if !rich || message.refusal.as_deref().is_some_and(|s| !s.is_empty()) {
            None
        } else {
            message
                .content
                .as_deref()
                .filter(|v| !v.is_empty())
                .map(serde_json::from_str)
                .transpose()?
        };
        let mut functionArguments = Vec::new();
        for call in message.toolCalls.iter().flatten() {
            if call.kind != "function" {
                continue;
            }
            let Some(function) = &call.function else {
                return Err(Error::InvalidResponse(
                    "Function call is missing function details",
                ));
            };
            let arguments = if names.contains(&function.name) {
                Some(serde_json::from_str(&function.arguments)?)
            } else {
                None
            };
            functionArguments.push(ParsedChatFunction {
                id: call.id.clone(),
                name: function.name.clone(),
                arguments,
            });
        }
        choices.push(ParsedChatChoice {
            index: choice.index,
            parsed,
            functionArguments,
        });
    }
    Ok(ParsedChatCompletion {
        completion,
        choices,
    })
}

fn TypedRequest<T: OpenAIJsonSchema>(
    request: &ChatCompletionCreateRequest,
    limits: SchemaLimits,
    requireStrict: bool,
) -> Result<ChatCompletionCreateRequest, Error> {
    ParsingTools(request, requireStrict)?;
    let name = T::SchemaName();
    ValidateName(name)?;
    let mut value = request.clone();
    value.responseFormat = Some(ChatResponseFormat::JsonSchema {
        jsonSchema: ChatJsonSchema {
            name: name.into(),
            schema: Some(NormalizeStrictJsonSchema(&T::JsonSchema(), limits)?),
            strict: Optional::Value(true),
            description: None,
        },
    });
    Ok(value)
}

impl ChatCompletionsResource<'_> {
    pub async fn Parse<T: DeserializeOwned + OpenAIJsonSchema>(
        &self,
        request: &ChatCompletionCreateRequest,
        limits: SchemaLimits,
        options: RequestOptions,
    ) -> Result<ParsedChatCompletion<T>, Error> {
        let request = TypedRequest::<T>(request, limits, true)?;
        let options = options.WithHeader("X-Stainless-Helper-Method", "chat.completions.parse")?;
        let body = request.Body(false)?;
        self.client
            .RequestTransform(
                Method::POST,
                "chat/completions",
                &[],
                Some(&body),
                &options,
                |raw| ParseChatCompletion(raw.Parse()?, &request),
            )
            .await
    }
    pub async fn ParseTools(
        &self,
        request: &ChatCompletionCreateRequest,
        options: RequestOptions,
    ) -> Result<ParsedChatCompletion<Value>, Error> {
        StrictTools(request)?;
        let options = options.WithHeader("X-Stainless-Helper-Method", "chat.completions.parse")?;
        let body = request.Body(false)?;
        self.client
            .RequestTransform(
                Method::POST,
                "chat/completions",
                &[],
                Some(&body),
                &options,
                |raw| ParseChatCompletionWith(raw.Parse()?, request, false, true),
            )
            .await
    }
    pub async fn Stream<T: DeserializeOwned + OpenAIJsonSchema>(
        &self,
        request: &ChatCompletionCreateRequest,
        limits: SchemaLimits,
        options: RequestOptions,
    ) -> Result<StructuredChatStream<T>, Error> {
        let request = TypedRequest::<T>(request, limits, false)?;
        self.StreamPrepared(request, limits, options, true).await
    }
    /// Stream tool results without requiring a rich output schema. Non-strict
    /// and non-function tools stay raw; only matching strict functions parse.
    pub async fn StreamTools(
        &self,
        request: &ChatCompletionCreateRequest,
        limits: SchemaLimits,
        options: RequestOptions,
    ) -> Result<StructuredChatStream<Value>, Error> {
        ParsingTools(request, false)?;
        self.StreamPrepared(request.clone(), limits, options, false)
            .await
    }
    async fn StreamPrepared<T: DeserializeOwned>(
        &self,
        request: ChatCompletionCreateRequest,
        limits: SchemaLimits,
        options: RequestOptions,
        rich: bool,
    ) -> Result<StructuredChatStream<T>, Error> {
        let options = options.WithHeader("X-Stainless-Helper-Method", "chat.completions.stream")?;
        let accumulator = ChatAccumulator::New(limits)?;
        CheckTree(&Value::Null, limits)?;
        let strictToolNames = ParsingTools(&request, false)?;
        let body = request.Body(true)?;
        let stream = self
            .client
            .OpenWithOptions(Method::POST, "chat/completions", &[], Some(&body), &options)
            .await?;
        Ok(StructuredChatStream {
            stream,
            request,
            accumulator,
            rich,
            partialLimits: limits,
            strictToolNames,
            allowCompletedEof: false,
            allowSparseTerminalChoices: false,
            completed: false,
            failed: false,
            _type: std::marker::PhantomData,
        })
    }
}

fn FinishFailure(reason: &str) -> Option<crate::ChatFinishReason> {
    match reason {
        "length" => Some(crate::ChatFinishReason::Length),
        "content_filter" => Some(crate::ChatFinishReason::ContentFilter),
        _ => None,
    }
}

fn StreamError() -> Error {
    Error::StreamProtocol("Invalid indexed chat completion delta")
}
fn CheckLimit() -> Error {
    Error::StreamProtocol("Chat snapshot exceeds configured bounds")
}

// Merge data like the pinned delta accumulator, with an explicit contiguous index
// and resource bound; duplicate indices (including in the initial chunk) merge.
fn MergeMap(
    acc: &mut Map<String, Value>,
    delta: Map<String, Value>,
    depth: usize,
    limits: SchemaLimits,
) -> Result<(), Error> {
    if depth > limits.maxDepth {
        return Err(CheckLimit());
    }
    for (key, v) in delta {
        let current = acc.entry(key.clone()).or_insert(Value::Null);
        if key == "index" || key == "type" {
            *current = v;
            continue;
        }
        Merge(current, v, depth + 1, limits)?;
    }
    Ok(())
}
fn HasIndex(v: &[Value]) -> bool {
    v.iter()
        .any(|x| x.as_object().is_some_and(|x| x.contains_key("index")))
}
fn Merge(acc: &mut Value, delta: Value, depth: usize, limits: SchemaLimits) -> Result<(), Error> {
    if depth > limits.maxDepth {
        return Err(CheckLimit());
    }
    if acc.is_null() {
        match delta {
            Value::Array(values) if HasIndex(&values) => {
                *acc = Value::Array(vec![]);
                return Merge(acc, Value::Array(values), depth + 1, limits);
            }
            Value::Object(values) => {
                let mut m = Map::new();
                MergeMap(&mut m, values, depth + 1, limits)?;
                *acc = Value::Object(m);
            }
            value => *acc = value,
        }
        return Ok(());
    }
    match (acc, delta) {
        (Value::String(a), Value::String(v)) => {
            if a.len().saturating_add(v.len()) > limits.maxBytes {
                return Err(CheckLimit());
            }
            a.push_str(&v);
        }
        (Value::Number(a), Value::Number(v)) => {
            let number = if let (Some(x), Some(y)) = (a.as_i64(), v.as_i64()) {
                x.checked_add(y).map(serde_json::Number::from)
            } else if let (Some(x), Some(y)) = (a.as_u64(), v.as_u64()) {
                x.checked_add(y).map(serde_json::Number::from)
            } else {
                a.as_f64()
                    .zip(v.as_f64())
                    .and_then(|(x, y)| serde_json::Number::from_f64(x + y))
            };
            *a = number.ok_or_else(StreamError)?;
        }
        (Value::Object(a), Value::Object(v)) => MergeMap(a, v, depth + 1, limits)?,
        (Value::Array(a), Value::Array(v)) => {
            if a.len().saturating_add(v.len()) > limits.maxNodes {
                return Err(CheckLimit());
            }
            if a.iter().all(|v| v.is_string() || v.is_number()) && (!a.is_empty() || !HasIndex(&v))
            {
                a.extend(v);
                return Ok(());
            }
            for item in v {
                let m = item.as_object().ok_or(Error::StreamProtocol(
                    "Unexpected list delta entry is not a dictionary",
                ))?;
                let rawIndex = m.get("index").ok_or(Error::StreamProtocol(
                    "Expected list delta entry to have an `index` key",
                ))?;
                let index = rawIndex
                    .as_u64()
                    .and_then(|n| usize::try_from(n).ok())
                    .ok_or(Error::StreamProtocol(
                        "Unexpected, list delta entry `index` value is not an integer",
                    ))?;
                if index > a.len() || index >= limits.maxNodes {
                    return Err(StreamError());
                }
                if index == a.len() {
                    let mut value = Value::Null;
                    Merge(&mut value, item, depth + 1, limits)?;
                    a.push(value);
                } else {
                    Merge(&mut a[index], item, depth + 1, limits)?;
                }
            }
        }
        // Pinned accumulator keeps previous values for mismatched types.
        (_, _) => (),
    }
    Ok(())
}
/// Merge a bounded raw stream delta without mutating either input.
pub fn MergeStreamDelta(
    initial: &Value,
    delta: &Value,
    limits: SchemaLimits,
) -> Result<Value, Error> {
    CheckTree(initial, limits)?;
    CheckTree(delta, limits)?;
    let mut merged = initial.as_object().ok_or_else(StreamError)?.clone();
    let change = delta.as_object().ok_or_else(StreamError)?.clone();
    MergeMap(&mut merged, change, 1, limits)?;
    let output = Value::Object(merged);
    CheckTree(&output, limits)?;
    Ok(output)
}

/// An opt-in native chunk/typed projection/snapshot record. The raw chunk is
/// never reconstructed from typed fields, so unknown fields remain exact.
pub struct ChatChunkUpdate {
    pub raw: Value,
    pub typed: ChatCompletionChunk,
    pub snapshot: Value,
}
impl fmt::Debug for ChatChunkUpdate {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("ChatChunkUpdate { .. }")
    }
}

#[derive(Clone)]
pub struct ChatAccumulator {
    header: Option<Map<String, Value>>,
    choices: BTreeMap<u32, Map<String, Value>>,
    limits: SchemaLimits,
    received: usize,
}
impl fmt::Debug for ChatAccumulator {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("ChatAccumulator")
            .field("choices", &self.choices.len())
            .field("receivedBytes", &self.received)
            .finish_non_exhaustive()
    }
}
impl ChatAccumulator {
    pub fn New(limits: SchemaLimits) -> Result<Self, Error> {
        if limits.maxDepth == 0
            || limits.maxDepth > 128
            || limits.maxNodes == 0
            || limits.maxNodes > 100_000
            || limits.maxBytes == 0
            || limits.maxBytes > 16 * 1024 * 1024
        {
            return Err(CheckLimit());
        }
        Ok(Self {
            header: None,
            choices: BTreeMap::new(),
            limits,
            received: 0,
        })
    }
    pub fn Accept(&mut self, chunk: &Value) -> Result<ChatCompletionChunk, Error> {
        CheckTree(chunk, self.limits)?;
        let mut candidate = self.clone();
        let typed = candidate.AcceptInPlace(chunk)?;
        if let Some(snapshot) = candidate.Snapshot() {
            CheckTree(&snapshot, self.limits)?;
        }
        *self = candidate;
        Ok(typed)
    }
    pub fn AcceptRecord(&mut self, chunk: &Value) -> Result<ChatChunkUpdate, Error> {
        let typed = self.Accept(chunk)?;
        Ok(ChatChunkUpdate {
            raw: chunk.clone(),
            typed,
            snapshot: self.Snapshot().ok_or_else(StreamError)?,
        })
    }
    fn AcceptInPlace(&mut self, chunk: &Value) -> Result<ChatCompletionChunk, Error> {
        let typed: ChatCompletionChunk = serde_json::from_value(chunk.clone())?;
        if typed.object != "chat.completion.chunk" || typed.id.is_empty() {
            return Err(StreamError());
        }
        self.received = self
            .received
            .checked_add(serde_json::to_vec(chunk)?.len())
            .ok_or_else(CheckLimit)?;
        if self.received > self.limits.maxBytes {
            return Err(CheckLimit());
        }
        let mut header = chunk.as_object().ok_or_else(StreamError)?.clone();
        let choices = header
            .remove("choices")
            .and_then(|v| v.as_array().cloned())
            .ok_or_else(StreamError)?;
        header.insert("object".into(), json!("chat.completion"));
        header.remove("obfuscation");
        if let Some(current) = &mut self.header {
            for key in ["id", "model", "created"] {
                if current.get(key) != header.get(key) {
                    return Err(StreamError());
                }
            }
            for key in ["usage", "system_fingerprint", "moderation"] {
                if let Some(value) = header.remove(key) {
                    current.insert(key.into(), value);
                }
            }
        } else {
            header.entry("system_fingerprint").or_insert(Value::Null);
            self.header = Some(header);
        }
        for (index, entry) in typed.choices.iter().zip(choices) {
            if index.index as usize >= self.limits.maxNodes {
                return Err(CheckLimit());
            }
            let mut value = entry.as_object().ok_or_else(StreamError)?.clone();
            let delta = value
                .remove("delta")
                .and_then(|v| v.as_object().cloned())
                .ok_or_else(StreamError)?;
            let state = self.choices.entry(index.index).or_insert_with(|| {
                let mut map = Map::new();
                for (key, data) in &value {
                    if !matches!(key.as_str(), "finish_reason" | "logprobs" | "message") {
                        map.insert(key.clone(), data.clone());
                    }
                }
                map.insert("index".into(), json!(index.index));
                map.insert("message".into(), json!({}));
                map
            });
            if state.get("finish_reason").is_some_and(|v| !v.is_null()) && !delta.is_empty() {
                return Err(StreamError());
            }
            let message = state
                .get_mut("message")
                .and_then(Value::as_object_mut)
                .ok_or_else(StreamError)?;
            MergeMap(message, delta, 1, self.limits)?;
            if let Some(reason) = value.remove("finish_reason").filter(|v| !v.is_null()) {
                state.insert("finish_reason".into(), reason);
            }
            if let Some(log) = value.remove("logprobs").filter(|v| !v.is_null()) {
                let acc = state.entry("logprobs").or_insert(Value::Null);
                // Logprobs are append-only arrays of objects rather than indexed deltas.
                if let (Some(a), Some(b)) = (acc.as_object_mut(), log.as_object()) {
                    for key in ["content", "refusal"] {
                        if let Some(items) = b.get(key).and_then(Value::as_array) {
                            let dest = a.entry(key).or_insert(Value::Null);
                            if dest.is_null() {
                                *dest = Value::Array(vec![]);
                            }
                            dest.as_array_mut()
                                .ok_or_else(StreamError)?
                                .extend(items.iter().cloned());
                        }
                    }
                } else {
                    *acc = log;
                }
            }
        }
        Ok(typed)
    }
    pub fn Snapshot(&self) -> Option<Value> {
        let mut value = self.header.clone()?;
        value.insert(
            "choices".into(),
            Value::Array(self.choices.values().cloned().map(Value::Object).collect()),
        );
        Some(Value::Object(value))
    }
    fn FinishAvailable(&self) -> Result<(Value, ChatCompletion, Vec<u32>), Error> {
        let raw = self.Snapshot().ok_or_else(StreamError)?;
        let mut completed = self.clone();
        let mut unfinished = Vec::new();
        for (index, choice) in &self.choices {
            if choice
                .get("finish_reason")
                .and_then(Value::as_str)
                .is_some()
            {
                continue;
            }
            // This narrow compatibility path only admits an abandoned placeholder
            // choice after an explicit [DONE], never partial output or tool data.
            if choice.iter().any(|(key, value)| match key.as_str() {
                "index" | "message" => false,
                "finish_reason" | "logprobs" => !value.is_null(),
                _ => true,
            }) {
                return Err(StreamError());
            }
            let message = choice
                .get("message")
                .and_then(Value::as_object)
                .ok_or_else(StreamError)?;
            if message.get("role").and_then(Value::as_str) != Some("assistant")
                || message.iter().any(|(key, value)| match key.as_str() {
                    "role" => false,
                    "content" | "refusal" => !value.is_null() && value.as_str() != Some(""),
                    "tool_calls" => {
                        !value.is_null() && !value.as_array().is_some_and(Vec::is_empty)
                    }
                    _ => true,
                })
            {
                return Err(StreamError());
            }
            unfinished.push(*index);
            completed.choices.remove(index);
        }
        Ok((raw, completed.Finish()?, unfinished))
    }
    pub fn Finish(&self) -> Result<ChatCompletion, Error> {
        let value = self.Snapshot().ok_or_else(StreamError)?;
        if self.choices.is_empty()
            || self
                .choices
                .values()
                .any(|c| c.get("finish_reason").and_then(Value::as_str).is_none())
        {
            return Err(Error::StreamProtocol("Missing terminal chat choice"));
        }
        let result: ChatCompletion = serde_json::from_value(value)?;
        for choice in &result.choices {
            if choice.message.toolCalls.iter().flatten().any(|call| {
                call.id.is_empty()
                    || call.kind == "function"
                        && call.function.as_ref().is_none_or(|f| f.name.is_empty())
            }) {
                return Err(StreamError());
            }
        }
        Ok(result)
    }
}

pub struct StructuredChatStream<T> {
    stream: SseStream,
    request: ChatCompletionCreateRequest,
    accumulator: ChatAccumulator,
    rich: bool,
    partialLimits: SchemaLimits,
    strictToolNames: Vec<String>,
    allowCompletedEof: bool,
    allowSparseTerminalChoices: bool,
    completed: bool,
    failed: bool,
    _type: std::marker::PhantomData<T>,
}
impl<T: DeserializeOwned> StructuredChatStream<T> {
    pub fn IsClosed(&self) -> bool {
        self.stream.IsClosed()
    }
    pub fn Close(&mut self) {
        self.stream.Close();
        self.failed = true;
    }
    pub fn Snapshot(&self) -> Option<Value> {
        self.accumulator.Snapshot()
    }
    /// Return the available JSON prefix for rich non-refused content,
    /// retaining complete nested members without fabricating a finished value.
    pub fn PartialContent(
        &self,
        choiceIndex: u32,
    ) -> Result<Option<crate::PartialJson::PartialJson>, Error> {
        if !self.rich {
            return Ok(None);
        };
        let Some(snapshot) = self.Snapshot() else {
            return Ok(None);
        };
        let Some(choice) = snapshot
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|choices| {
                choices.iter().find(|c| {
                    c.get("index").and_then(Value::as_u64) == Some(u64::from(choiceIndex))
                })
            })
        else {
            return Ok(None);
        };
        let Some(message) = choice.get("message") else {
            return Ok(None);
        };
        self.ParseContentPrefix(message)
    }

    pub(crate) fn ParseContentPrefix(
        &self,
        message: &Value,
    ) -> Result<Option<crate::PartialJson::PartialJson>, Error> {
        if !self.rich {
            return Ok(None);
        }
        if message
            .get("refusal")
            .and_then(Value::as_str)
            .is_some_and(|v| !v.is_empty())
        {
            return Ok(None);
        }
        message
            .get("content")
            .and_then(Value::as_str)
            .map(|text| crate::PartialJson::ParsePartialJson(text, self.partialLimits))
            .transpose()
    }
    /// Partial function arguments are available only for exact named strict
    /// functions supplied by this request; other tools remain raw snapshots.
    pub fn PartialFunctionArguments(
        &self,
        choiceIndex: u32,
        toolIndex: usize,
    ) -> Result<Option<crate::PartialJson::PartialJson>, Error> {
        let Some(snapshot) = self.Snapshot() else {
            return Ok(None);
        };
        let Some(choice) = snapshot
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|choices| {
                choices.iter().find(|c| {
                    c.get("index").and_then(Value::as_u64) == Some(u64::from(choiceIndex))
                })
            })
        else {
            return Ok(None);
        };
        let Some(tool) = choice
            .pointer("/message/tool_calls")
            .and_then(Value::as_array)
            .and_then(|calls| calls.get(toolIndex))
        else {
            return Ok(None);
        };
        self.ParseToolPrefix(tool)
    }

    pub(crate) fn ParseToolPrefix(
        &self,
        tool: &Value,
    ) -> Result<Option<crate::PartialJson::PartialJson>, Error> {
        if tool.get("type").and_then(Value::as_str) != Some("function") {
            return Ok(None);
        }
        let Some(name) = tool.pointer("/function/name").and_then(Value::as_str) else {
            return Ok(None);
        };
        if !self.strictToolNames.iter().any(|known| known == name) {
            return Ok(None);
        }
        tool.pointer("/function/arguments")
            .and_then(Value::as_str)
            .map(|text| crate::PartialJson::ParsePartialJson(text, self.partialLimits))
            .transpose()
    }
    /// Opt in to clean EOF only after all typed choices have terminal finish reasons.
    /// Transport errors and incomplete choices still fail and close the owned body.
    pub fn AllowCompletedEof(mut self) -> Self {
        self.allowCompletedEof = true;
        self
    }

    /// Explicit compatibility for an SSE [DONE] with abandoned role-only
    /// choices alongside valid completed choices. No incomplete content/tools,
    /// no clean-EOF relaxation, and no changes to strict Collect().
    pub fn AllowSparseTerminalChoices(mut self) -> Self {
        self.allowSparseTerminalChoices = true;
        self
    }

    /// Switch to ordered typed event batches before consuming the first chunk.
    pub fn IntoEvents(self) -> Result<crate::ChatStreamEvents::ChatEventStream<T>, Error> {
        if self.accumulator.header.is_some() || self.completed || self.failed {
            return Err(Error::InvalidRequest(
                "Event mode must start before consuming the stream".into(),
            ));
        }
        let maxBytes = self.partialLimits.maxBytes;
        Ok(crate::ChatStreamEvents::ChatEventStream::New(
            self, maxBytes,
        ))
    }

    pub async fn Next(&mut self) -> Result<Option<ChatCompletionChunk>, Error> {
        Ok(self.NextRecordParts().await?.map(|(_, typed)| typed))
    }

    pub async fn NextUpdate(&mut self) -> Result<Option<ChatChunkUpdate>, Error> {
        let Some((raw, typed)) = self.NextRecordParts().await? else {
            return Ok(None);
        };
        Ok(Some(ChatChunkUpdate {
            raw,
            typed,
            snapshot: self.accumulator.Snapshot().ok_or_else(StreamError)?,
        }))
    }

    async fn NextRecordParts(&mut self) -> Result<Option<(Value, ChatCompletionChunk)>, Error> {
        if self.failed {
            return Err(StreamError());
        }
        if self.completed {
            return Ok(None);
        }
        let result = async {
            while let Some(event) = self.stream.Next().await? {
                if event.eventType.as_deref() == Some("error") {
                    return Err(Error::StreamProtocol("Remote SSE error"));
                }
                if event.data == "[DONE]" {
                    if self.allowSparseTerminalChoices {
                        self.accumulator.FinishAvailable()?;
                    } else {
                        self.accumulator.Finish()?;
                    }
                    self.completed = true;
                    self.stream.Close();
                    return Ok(None);
                }
                if event.data.is_empty() {
                    continue;
                }
                let chunk: Value = serde_json::from_str(&event.data)?;
                let typed = self.accumulator.Accept(&chunk)?;
                for choice in &typed.choices {
                    if let Some(reason) = choice.finishReason.as_deref().and_then(FinishFailure) {
                        return Err(Error::ChatFinish(Box::new(crate::ChatFinishFailure::New(
                            reason,
                            self.accumulator.Snapshot().ok_or_else(StreamError)?,
                        ))));
                    }
                }
                return Ok(Some((chunk, typed)));
            }
            if self.allowCompletedEof {
                self.accumulator.Finish()?;
                self.completed = true;
                self.stream.Close();
                return Ok(None);
            }
            Err(Error::StreamProtocol(
                "Structured chat stream ended without [DONE]",
            ))
        }
        .await;
        if result.is_err() {
            self.failed = true;
            self.stream.Close();
        }
        result
    }
    pub async fn CollectAvailable(mut self) -> Result<AvailableChatCompletion<T>, Error> {
        if !self.allowSparseTerminalChoices {
            self.stream.Close();
            return Err(Error::InvalidRequest(
                "Sparse terminal choice compatibility was not selected".into(),
            ));
        }
        while self.Next().await?.is_some() {}
        let (raw, completed, unfinishedChoiceIndices) = self.accumulator.FinishAvailable()?;
        let complete = ParseChatCompletionWith(completed, &self.request, self.rich, false)?;
        Ok(AvailableChatCompletion {
            raw,
            complete,
            unfinishedChoiceIndices,
        })
    }
    pub async fn Collect(mut self) -> Result<ParsedChatCompletion<T>, Error> {
        while self.Next().await?.is_some() {}
        ParseChatCompletionWith(self.accumulator.Finish()?, &self.request, self.rich, false)
    }
}
