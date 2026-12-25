use crate::{ClientModule::RequestId, Error};
use reqwest::{Response, StatusCode, header::HeaderMap};
use serde::de::DeserializeOwned;
use std::fmt;

pub struct BinaryStream {
    callSummary: Option<std::sync::Arc<crate::RetryObservation::CallFinishedEvent>>,
    response: Option<Response>,
    status: StatusCode,
    headers: HeaderMap,
    received: usize,
    limit: usize,
    failed: bool,
}

impl fmt::Debug for BinaryStream {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("BinaryStream")
            .field("status", &self.status)
            .field("received", &self.received)
            .field("limit", &self.limit)
            .field("closed", &self.response.is_none())
            .field("failed", &self.failed)
            .finish_non_exhaustive()
    }
}

impl BinaryStream {
    pub(crate) fn New(response: Response, limit: usize) -> Result<Self, Error> {
        let status = response.status();
        if response
            .content_length()
            .is_some_and(|length| length > limit as u64)
        {
            return Err(Error::ResponseTooLarge { limit, status });
        }
        let headers = response.headers().clone();
        Ok(Self {
            callSummary: None,
            response: Some(response),
            status,
            headers,
            received: 0,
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
    pub fn BytesRead(&self) -> usize {
        self.received
    }
    pub fn IsClosed(&self) -> bool {
        self.response.is_none()
    }

    pub fn Close(&mut self) {
        self.response = None;
    }

    // Consume a fresh owned response into a bounded JSON value, closing on EOF or read failure.
    pub async fn ReadJson<T: DeserializeOwned>(&mut self, maxBytes: usize) -> Result<T, Error> {
        if maxBytes == 0 || maxBytes > 128 * 1024 * 1024 {
            return Err(Error::InvalidRequest(
                "Invalid JSON response byte limit".into(),
            ));
        }
        if self.failed || self.IsClosed() || self.received != 0 {
            return Err(Error::InvalidRequest(
                "JSON parsing requires a fresh response body".into(),
            ));
        }
        self.limit = self.limit.min(maxBytes);
        if self
            .response
            .as_ref()
            .and_then(Response::content_length)
            .is_some_and(|length| length > self.limit as u64)
        {
            self.failed = true;
            self.Close();
            return Err(Error::ResponseTooLarge {
                limit: self.limit,
                status: self.status,
            });
        }
        let mut body = Vec::new();
        while let Some(chunk) = self.Next().await? {
            body.extend_from_slice(&chunk);
        }
        let input = if body.is_empty() {
            b"null" as &[u8]
        } else {
            &body
        };
        serde_json::from_slice(input).map_err(|error| Error::FromJson(error, self.RequestId()))
    }

    pub async fn Next(&mut self) -> Result<Option<Vec<u8>>, Error> {
        if self.failed {
            return Err(Error::InvalidRequest("Binary stream has failed".into()));
        }
        let Some(response) = self.response.as_mut() else {
            return Ok(None);
        };
        match response.chunk().await {
            Ok(Some(bytes)) => {
                if bytes.len() > self.limit.saturating_sub(self.received) {
                    self.failed = true;
                    self.Close();
                    return Err(Error::ResponseTooLarge {
                        limit: self.limit,
                        status: self.status,
                    });
                }
                self.received += bytes.len();
                Ok(Some(bytes.to_vec()))
            }
            Ok(None) => {
                self.Close();
                Ok(None)
            }
            Err(error) => {
                self.failed = true;
                self.Close();
                Err(Error::FromTransport(error))
            }
        }
    }
}
