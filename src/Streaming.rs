use crate::ClientModule::RequestId;
use crate::Error;
use reqwest::{Response, StatusCode, header::HeaderMap};
use serde::de::DeserializeOwned;
use std::fmt;

pub struct SseEvent {
    pub eventType: Option<String>,
    pub data: String,
    pub id: Option<String>,
    pub retryMillis: Option<u64>,
}

impl fmt::Debug for SseEvent {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("SseEvent")
            .field("dataBytes", &self.data.len())
            .field("hasType", &self.eventType.is_some())
            .field("hasId", &self.id.is_some())
            .field("retryMillis", &self.retryMillis)
            .finish()
    }
}

pub struct SseStream {
    callSummary: Option<std::sync::Arc<crate::RetryObservation::CallFinishedEvent>>,
    response: Option<Response>,
    status: StatusCode,
    headers: HeaderMap,
    pending: Vec<u8>,
    offset: usize,
    line: Vec<u8>,
    data: Vec<String>,
    eventType: Option<String>,
    lastId: Option<String>,
    retry: Option<u64>,
    seen: bool,
    skipLf: bool,
    firstLine: bool,
    eventBytes: usize,
    limit: usize,
    failed: bool,
}

impl fmt::Debug for SseStream {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("SseStream")
            .field("status", &self.status)
            .field("closed", &self.response.is_none())
            .field("failed", &self.failed)
            .finish_non_exhaustive()
    }
}

impl SseStream {
    pub(crate) fn New(response: Response, limit: usize) -> Result<Self, Error> {
        if !response
            .headers()
            .get("content-type")
            .and_then(|h| h.to_str().ok())
            .is_some_and(|value| {
                value
                    .split(';')
                    .next()
                    .is_some_and(|kind| kind.trim().eq_ignore_ascii_case("text/event-stream"))
            })
        {
            return Err(Error::StreamProtocol("Expected text/event-stream response"));
        }
        let status = response.status();
        let headers = response.headers().clone();
        Ok(Self {
            callSummary: None,
            response: Some(response),
            status,
            headers,
            pending: Vec::new(),
            offset: 0,
            line: Vec::new(),
            data: Vec::new(),
            eventType: None,
            lastId: None,
            retry: None,
            seen: false,
            skipLf: false,
            firstLine: true,
            eventBytes: 0,
            limit,
            failed: false,
        })
    }

    pub(crate) fn WithCallSummary(
        mut self,
        summary: std::sync::Arc<crate::RetryObservation::CallFinishedEvent>,
    ) -> Self {
        self.callSummary = Some(summary);
        self
    }
    pub fn CallSummary(&self) -> Option<&crate::RetryObservation::CallFinishedEvent> {
        self.callSummary.as_deref()
    }
    pub fn RetriesTaken(&self) -> u32 {
        self.CallSummary().map_or(0, |summary| summary.retriesSent)
    }
    pub fn Status(&self) -> StatusCode {
        self.status
    }
    pub fn Headers(&self) -> &HeaderMap {
        &self.headers
    }
    pub fn RequestId(&self) -> Option<String> {
        RequestId(&self.headers)
    }
    pub fn IsClosed(&self) -> bool {
        self.response.is_none()
    }

    // Dropping the owned reqwest response also releases the local body handle.
    pub fn Close(&mut self) {
        self.response = None;
        self.pending.clear();
        self.offset = 0;
        self.line.clear();
        self.data.clear();
        self.seen = false;
    }

    fn FinishLine(&mut self) -> Result<Option<SseEvent>, Error> {
        let bytes = std::mem::take(&mut self.line);
        let text =
            std::str::from_utf8(&bytes).map_err(|_| Error::StreamProtocol("Invalid UTF-8"))?;
        let text = if self.firstLine {
            self.firstLine = false;
            text.strip_prefix('\u{feff}').unwrap_or(text)
        } else {
            text
        };
        if text.is_empty() {
            self.eventBytes = 0;
            if !self.seen {
                return Ok(None);
            }
            self.seen = false;
            let event = SseEvent {
                eventType: self.eventType.take(),
                data: std::mem::take(&mut self.data).join("\n"),
                id: self.lastId.clone(),
                retryMillis: self.retry.take(),
            };
            return Ok(Some(event));
        }
        if text.starts_with(':') {
            return Ok(None);
        }
        let (field, value) = text.split_once(':').unwrap_or((text, ""));
        let value = value.strip_prefix(' ').unwrap_or(value);
        match field {
            "data" => {
                self.seen = true;
                self.data.push(value.to_owned());
            }
            "event" => {
                self.seen = true;
                self.eventType = if value.is_empty() {
                    None
                } else {
                    Some(value.to_owned())
                };
            }
            "id" if !value.contains('\0') => {
                self.seen = true;
                self.lastId = Some(value.to_owned());
            }
            "retry" if !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) => {
                if let Ok(number) = value.parse::<u64>() {
                    self.seen = true;
                    self.retry = Some(number);
                }
            }
            _ => (),
        }
        Ok(None)
    }

    fn ConsumeByte(&mut self, byte: u8) -> Result<Option<SseEvent>, Error> {
        if self.skipLf {
            self.skipLf = false;
            if byte == b'\n' {
                return Ok(None);
            }
        }
        if self.eventBytes >= self.limit {
            return Err(Error::StreamProtocol("Event exceeds configured byte limit"));
        }
        self.eventBytes += 1;
        if byte == b'\r' || byte == b'\n' {
            self.skipLf = byte == b'\r';
            self.FinishLine()
        } else {
            self.line.push(byte);
            Ok(None)
        }
    }

    async fn ReadNext(&mut self) -> Result<Option<SseEvent>, Error> {
        loop {
            while self.offset < self.pending.len() {
                let byte = self.pending[self.offset];
                self.offset += 1;
                if let Some(event) = self.ConsumeByte(byte)? {
                    return Ok(Some(event));
                }
            }
            let Some(response) = self.response.as_mut() else {
                return Ok(None);
            };
            match response.chunk().await.map_err(Error::FromTransport)? {
                Some(bytes) => {
                    self.pending = bytes.to_vec();
                    self.offset = 0;
                }
                None => {
                    // An unterminated event is not a complete SSE event.
                    self.Close();
                    return Ok(None);
                }
            }
        }
    }

    pub async fn Next(&mut self) -> Result<Option<SseEvent>, Error> {
        if self.failed {
            return Err(Error::StreamProtocol("Stream has failed"));
        }
        let result = self.ReadNext().await;
        if result.is_err() {
            self.failed = true;
            self.Close();
        }
        result
    }

    // Raw Next exposes named/empty events; JSON Next interprets [DONE] and
    // intentionally does not invent application-specific terminal events.
    pub async fn NextJson<T: DeserializeOwned>(&mut self) -> Result<Option<T>, Error> {
        while let Some(event) = self.Next().await? {
            if event.data == "[DONE]" {
                self.Close();
                return Ok(None);
            }
            if event.eventType.as_deref() == Some("error") {
                self.failed = true;
                self.Close();
                return Err(Error::StreamProtocol("Remote SSE error"));
            }
            if event.data.is_empty() {
                continue;
            }
            match serde_json::from_str::<T>(&event.data) {
                Ok(value) => return Ok(Some(value)),
                Err(error) => {
                    let failure = Error::FromJson(error, self.RequestId());
                    self.failed = true;
                    self.Close();
                    return Err(failure);
                }
            }
        }
        Ok(None)
    }
}
