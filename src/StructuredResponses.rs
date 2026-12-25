use crate::{
    Error,
    Models::Optional,
    RequestOptions,
    Responses::{
        Response, ResponseCreateRequest, ResponseStreamEvent, ResponseTextFormat, ResponseTool,
        ResponsesResource,
    },
    SseStream,
    Structured::{NormalizeStrictJsonSchema, OpenAIJsonSchema, SchemaLimits},
    StructuredChat::ValidateName,
};
use reqwest::Method;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::fmt;

#[derive(Clone, PartialEq)]
pub struct ParsedResponseText<T> {
    pub outputIndex: usize,
    pub contentIndex: usize,
    pub value: T,
}
#[derive(Clone, PartialEq)]
pub struct ParsedResponseFunction {
    pub outputIndex: usize,
    pub callId: Option<String>,
    pub name: String,
    pub namespace: Option<String>,
    pub arguments: Option<Value>,
}
impl ParsedResponseFunction {
    pub fn Decode<T: DeserializeOwned>(&self) -> Result<Option<T>, Error> {
        self.arguments
            .as_ref()
            .map(|value| serde_json::from_value(value.clone()).map_err(Error::from))
            .transpose()
    }
}
#[derive(Clone, PartialEq)]
pub struct ResponseOutputProjection<T> {
    pub output: Vec<Value>,
    pub texts: Vec<ParsedResponseText<T>>,
    pub functions: Vec<ParsedResponseFunction>,
}
impl<T> fmt::Debug for ResponseOutputProjection<T> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("ResponseOutputProjection")
            .field("items", &self.output.len())
            .field("texts", &self.texts.len())
            .finish_non_exhaustive()
    }
}
#[derive(Clone, PartialEq)]
pub struct ParsedResponse<T> {
    pub response: Response,
    /// Original provider response, including future fields and explicit nulls.
    pub raw: Value,
    pub texts: Vec<ParsedResponseText<T>>,
    pub functions: Vec<ParsedResponseFunction>,
}
impl<T> ParsedResponse<T> {
    pub fn OutputParsed(&self) -> Option<&T> {
        self.texts.first().map(|p| &p.value)
    }
}
impl<T> fmt::Debug for ParsedResponse<T> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("ParsedResponse")
            .field("texts", &self.texts.len())
            .field("functions", &self.functions.len())
            .finish_non_exhaustive()
    }
}

pub fn StrictResponseFunction<T: OpenAIJsonSchema>(
    name: &str,
    limits: SchemaLimits,
) -> Result<ResponseTool, Error> {
    ValidateName(name)?;
    Ok(ResponseTool::Function(
        name,
        Some(NormalizeStrictJsonSchema(&T::JsonSchema(), limits)?),
        Some(true),
    ))
}

fn FunctionTool<'a>(tools: &'a [Value], name: &str, namespace: Option<&str>) -> Option<&'a Value> {
    if let Some(namespace) = namespace {
        for tool in tools {
            if tool.get("type").and_then(Value::as_str) == Some("namespace")
                && tool.get("name").and_then(Value::as_str) == Some(namespace)
            {
                return tool
                    .get("tools")
                    .and_then(Value::as_array)?
                    .iter()
                    .find(|v| {
                        v.get("type").and_then(Value::as_str) == Some("function")
                            && v.get("name").and_then(Value::as_str) == Some(name)
                    });
            }
        }
        if namespace != name {
            return None;
        }
    }
    tools.iter().find(|v| {
        v.get("type").and_then(Value::as_str) == Some("function")
            && v.get("name").and_then(Value::as_str) == Some(name)
    })
}

/// Parse only final-answer/legacy-phase output_text items. Never concatenate
/// independent output items into a fictitious JSON object or execute functions.
pub fn ParseStructuredResponse<T: DeserializeOwned>(
    raw: Value,
    request: &ResponseCreateRequest,
) -> Result<ParsedResponse<T>, Error> {
    ParseStructuredWith(raw, request, true)
}
pub fn LooseResponseOutputText(raw: &Value) -> String {
    let mut result = String::new();
    if let Some(items) = raw.get("output").and_then(Value::as_array) {
        for item in items {
            if item.get("type").and_then(Value::as_str) != Some("message") {
                continue;
            }
            if let Some(parts) = item.get("content").and_then(Value::as_array) {
                for part in parts {
                    if part.get("type").and_then(Value::as_str) == Some("output_text")
                        && let Some(text) = part.get("text").and_then(Value::as_str)
                    {
                        result.push_str(text);
                    }
                }
            }
        }
    }
    result
}
/// Independent loose wire projection: no fabricated ID/model fields. Normalizes
/// missing/null output to an empty projection, retains all original item fields.
pub fn ProjectResponseOutput<T: DeserializeOwned>(
    raw: &Value,
    request: &ResponseCreateRequest,
    rich: bool,
) -> Result<ResponseOutputProjection<T>, Error> {
    let tools = request
        .tools
        .iter()
        .flatten()
        .map(serde_json::to_value)
        .collect::<Result<Vec<_>, _>>()?;
    let object = raw
        .as_object()
        .ok_or(Error::InvalidResponse("Expected response object"))?;
    let output = match object.get("output") {
        None | Some(Value::Null) => vec![],
        Some(Value::Array(items)) => items.clone(),
        _ => return Err(Error::InvalidResponse("Expected response output array")),
    };
    let mut texts = Vec::new();
    let mut functions = Vec::new();
    for (outputIndex, item) in output.iter().enumerate() {
        match item.get("type").and_then(Value::as_str) {
            Some("message") => {
                if !rich
                    || item
                        .get("phase")
                        .is_some_and(|v| !v.is_null() && v.as_str() != Some("final_answer"))
                {
                    continue;
                }
                if let Some(parts) = item.get("content").and_then(Value::as_array) {
                    for (contentIndex, part) in parts.iter().enumerate() {
                        if part.get("type").and_then(Value::as_str) == Some("output_text") {
                            let text = part
                                .get("text")
                                .and_then(Value::as_str)
                                .ok_or(Error::InvalidResponse("Missing output text"))?;
                            texts.push(ParsedResponseText {
                                outputIndex,
                                contentIndex,
                                value: serde_json::from_str(text)?,
                            });
                        }
                    }
                } else if item.get("content").is_some_and(|v| !v.is_null()) {
                    return Err(Error::InvalidResponse("Invalid response message content"));
                }
            }
            Some("function_call") => {
                let name = item
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or(Error::InvalidResponse("Missing function call name"))?;
                let namespace = item.get("namespace").and_then(Value::as_str);
                let tool = FunctionTool(&tools, name, namespace);
                let arguments =
                    if tool.and_then(|x| x.get("strict")).and_then(Value::as_bool) == Some(true) {
                        Some(serde_json::from_str(
                            item.get("arguments")
                                .and_then(Value::as_str)
                                .ok_or(Error::InvalidResponse("Missing function arguments"))?,
                        )?)
                    } else {
                        None
                    };
                functions.push(ParsedResponseFunction {
                    outputIndex,
                    callId: item
                        .get("call_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    namespace: namespace.map(str::to_owned),
                    name: name.into(),
                    arguments,
                });
            }
            _ => (),
        }
    }
    Ok(ResponseOutputProjection {
        output,
        texts,
        functions,
    })
}
fn ParseStructuredWith<T: DeserializeOwned>(
    raw: Value,
    request: &ResponseCreateRequest,
    rich: bool,
) -> Result<ParsedResponse<T>, Error> {
    let projection = ProjectResponseOutput(&raw, request, rich)?;
    let mut normalized = raw.clone();
    let object = normalized
        .as_object_mut()
        .ok_or(Error::InvalidResponse("Expected response object"))?;
    object.insert("output".into(), Value::Array(projection.output));
    let response = serde_json::from_value(normalized)?;
    Ok(ParsedResponse {
        response,
        raw,
        texts: projection.texts,
        functions: projection.functions,
    })
}

fn TypedRequest<T: OpenAIJsonSchema>(
    request: &ResponseCreateRequest,
    limits: SchemaLimits,
) -> Result<ResponseCreateRequest, Error> {
    let name = T::SchemaName();
    ValidateName(name)?;
    let mut request = request.clone();
    let text = request.text.get_or_insert_with(Default::default);
    text.format = Some(ResponseTextFormat::JsonSchema {
        name: name.into(),
        schema: NormalizeStrictJsonSchema(&T::JsonSchema(), limits)?,
        strict: Optional::Value(true),
        description: None,
    });
    Ok(request)
}
impl ResponsesResource<'_> {
    /// Explicit loose raw JSON path; does not fabricate missing typed headers.
    pub async fn CreateLoose(
        &self,
        request: &ResponseCreateRequest,
        options: RequestOptions,
    ) -> Result<Value, Error> {
        let body = request.Body(false)?;
        self.client
            .RequestWithOptions(Method::POST, "responses", &[], Some(&body), &options)
            .await
    }
    pub async fn Parse<T: DeserializeOwned + OpenAIJsonSchema>(
        &self,
        request: &ResponseCreateRequest,
        limits: SchemaLimits,
        options: RequestOptions,
    ) -> Result<ParsedResponse<T>, Error> {
        let request = TypedRequest::<T>(request, limits)?;
        let body = request.Body(false)?;
        self.client
            .RequestTransform(
                Method::POST,
                "responses",
                &[],
                Some(&body),
                &options,
                |raw| ParseStructuredResponse(raw.Parse()?, &request),
            )
            .await
    }
    pub async fn ParseTools(
        &self,
        request: &ResponseCreateRequest,
        options: RequestOptions,
    ) -> Result<ParsedResponse<Value>, Error> {
        let body = request.Body(false)?;
        self.client
            .RequestTransform(
                Method::POST,
                "responses",
                &[],
                Some(&body),
                &options,
                |raw| ParseStructuredWith(raw.Parse()?, request, false),
            )
            .await
    }
    pub async fn Stream<T: DeserializeOwned + OpenAIJsonSchema>(
        &self,
        request: &ResponseCreateRequest,
        limits: SchemaLimits,
        options: RequestOptions,
    ) -> Result<StructuredResponseStream<T>, Error> {
        let request = TypedRequest::<T>(request, limits)?;
        let body = request.Body(true)?;
        let stream = self
            .client
            .OpenWithOptions(Method::POST, "responses", &[], Some(&body), &options)
            .await?;
        Ok(StructuredResponseStream {
            stream,
            request,
            terminal: None,
            ended: false,
            failed: false,
        })
    }
}
pub struct StructuredResponseStream<T> {
    stream: SseStream,
    request: ResponseCreateRequest,
    terminal: Option<ParsedResponse<T>>,
    ended: bool,
    failed: bool,
}
impl<T: DeserializeOwned> StructuredResponseStream<T> {
    pub fn IsClosed(&self) -> bool {
        self.stream.IsClosed()
    }
    pub fn Close(&mut self) {
        self.stream.Close();
        self.failed = true;
    }
    pub fn Final(&self) -> Option<&ParsedResponse<T>> {
        self.terminal.as_ref()
    }
    pub async fn Next(&mut self) -> Result<Option<ResponseStreamEvent>, Error> {
        if self.failed {
            return Err(Error::StreamProtocol(
                "Structured response stream has failed",
            ));
        }
        if self.ended {
            return Ok(None);
        }
        let result = async {
            while let Some(event) = self.stream.Next().await? {
                if event.eventType.as_deref() == Some("error") {
                    return Err(Error::StreamProtocol("Remote SSE error"));
                }
                if event.data.is_empty() {
                    continue;
                }
                if event.data == "[DONE]" {
                    return Err(Error::StreamProtocol(
                        "Response stream missing terminal response",
                    ));
                }
                let original: Value = serde_json::from_str(&event.data)?;
                let kind = original
                    .get("type")
                    .and_then(Value::as_str)
                    .ok_or(Error::StreamProtocol("Missing response event type"))?;
                let terminal = matches!(
                    kind,
                    "response.completed" | "response.incomplete" | "response.failed"
                );
                let mut normalized = original.clone();
                if let Some(response) = normalized
                    .get_mut("response")
                    .and_then(Value::as_object_mut)
                    && response.get("output").is_none_or(Value::is_null)
                {
                    response.insert("output".into(), Value::Array(vec![]));
                }
                let typed = serde_json::from_value(normalized)?;
                if terminal {
                    let raw = original
                        .get("response")
                        .cloned()
                        .ok_or(Error::StreamProtocol("Terminal event missing response"))?;
                    if kind == "response.completed" {
                        self.terminal = Some(ParseStructuredResponse(raw, &self.request)?);
                    }
                    self.ended = true;
                    self.stream.Close();
                }
                return Ok(Some(typed));
            }
            Err(Error::StreamProtocol(
                "Response stream ended without a terminal response",
            ))
        }
        .await;
        if result.is_err() {
            self.failed = true;
            self.stream.Close();
        }
        result
    }
    pub async fn Collect(mut self) -> Result<ParsedResponse<T>, Error> {
        while self.Next().await?.is_some() {}
        self.terminal
            .take()
            .ok_or(Error::StreamProtocol("Missing terminal response"))
    }
}
