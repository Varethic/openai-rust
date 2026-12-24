use crate::{ClientModule::RequestId, Error};
use reqwest::{Response, StatusCode, header::HeaderMap};
use std::fmt;

pub struct BinaryStream {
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
            response: Some(response),
            status,
            headers,
            received: 0,
            limit,
            failed: false,
        })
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
