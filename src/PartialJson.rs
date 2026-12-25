// Bounded partial JSON for incremental structured output. An unfinished
// scalar is omitted; completed nested prefixes are retained. Malformed
// input is not converted to a fabricated complete value.
use crate::{Error, Structured::SchemaLimits};
use serde_json::{Map, Value};

#[derive(Clone, PartialEq)]
pub struct PartialJson {
    pub value: Option<Value>,
    pub complete: bool,
}
impl std::fmt::Debug for PartialJson {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("PartialJson")
            .field("hasValue", &self.value.is_some())
            .field("complete", &self.complete)
            .finish_non_exhaustive()
    }
}
impl PartialJson {
    fn Complete(value: Value) -> Self {
        Self {
            value: Some(value),
            complete: true,
        }
    }
    fn Prefix(value: Option<Value>) -> Self {
        Self {
            value,
            complete: false,
        }
    }
}

fn Invalid() -> Error {
    Error::InvalidResponse("Malformed partial structured JSON")
}
fn Limit() -> Error {
    Error::StreamProtocol("Partial structured JSON exceeds limits")
}
struct Parser<'a> {
    input: &'a [u8],
    at: usize,
    nodes: usize,
    limit: SchemaLimits,
}
impl Parser<'_> {
    fn Peek(&self) -> Option<u8> {
        self.input.get(self.at).copied()
    }
    fn Skip(&mut self) {
        while self
            .Peek()
            .is_some_and(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
        {
            self.at += 1;
        }
    }
    fn Read(&mut self, depth: usize) -> Result<PartialJson, Error> {
        self.nodes = self.nodes.checked_add(1).ok_or_else(Limit)?;
        if self.nodes > self.limit.maxNodes || depth > self.limit.maxDepth {
            return Err(Limit());
        }
        self.Skip();
        match self.Peek() {
            None => Ok(PartialJson::Prefix(None)),
            Some(b'{') => self.Object(depth + 1),
            Some(b'[') => self.Array(depth + 1),
            Some(b'"') => self.String(),
            Some(b't') => self.Literal(b"true", Value::Bool(true)),
            Some(b'f') => self.Literal(b"false", Value::Bool(false)),
            Some(b'n') => self.Literal(b"null", Value::Null),
            Some(b'-' | b'0'..=b'9') => self.Number(),
            _ => Err(Invalid()),
        }
    }
    fn Literal(&mut self, token: &[u8], value: Value) -> Result<PartialJson, Error> {
        for &b in token {
            match self.Peek() {
                None => return Ok(PartialJson::Prefix(None)),
                Some(actual) if actual == b => self.at += 1,
                _ => return Err(Invalid()),
            }
        }
        Ok(PartialJson::Complete(value))
    }
    fn String(&mut self) -> Result<PartialJson, Error> {
        let start = self.at;
        self.at += 1;
        loop {
            let Some(b) = self.Peek() else {
                return Ok(PartialJson::Prefix(None));
            };
            self.at += 1;
            match b {
                b'"' => {
                    let value = serde_json::from_slice::<Value>(&self.input[start..self.at])
                        .map_err(|_| Invalid())?;
                    return Ok(PartialJson::Complete(value));
                }
                b'\\' => {
                    let Some(escape) = self.Peek() else {
                        return Ok(PartialJson::Prefix(None));
                    };
                    self.at += 1;
                    match escape {
                        b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => (),
                        b'u' => {
                            for _ in 0..4 {
                                let Some(h) = self.Peek() else {
                                    return Ok(PartialJson::Prefix(None));
                                };
                                if !h.is_ascii_hexdigit() {
                                    return Err(Invalid());
                                }
                                self.at += 1;
                            }
                        }
                        _ => return Err(Invalid()),
                    }
                }
                0..=31 => return Err(Invalid()),
                _ => (),
            }
        }
    }
    fn Number(&mut self) -> Result<PartialJson, Error> {
        let start = self.at;
        while self
            .Peek()
            .is_some_and(|b| matches!(b, b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'))
        {
            self.at += 1;
        }
        match serde_json::from_slice::<Value>(&self.input[start..self.at]) {
            Ok(value @ Value::Number(_)) => Ok(PartialJson::Complete(value)),
            Err(error) if error.is_eof() && self.at == self.input.len() => {
                Ok(PartialJson::Prefix(None))
            }
            _ => Err(Invalid()),
        }
    }
    fn Object(&mut self, depth: usize) -> Result<PartialJson, Error> {
        self.at += 1;
        self.Skip();
        let mut data = Map::new();
        if self.Peek() == Some(b'}') {
            self.at += 1;
            return Ok(PartialJson::Complete(Value::Object(data)));
        }
        loop {
            self.Skip();
            match self.Peek() {
                None => return Ok(PartialJson::Prefix(Some(Value::Object(data)))),
                Some(b'"') => (),
                _ => return Err(Invalid()),
            }
            let key = self.String()?;
            let Some(Value::String(key)) = key.value else {
                return Ok(PartialJson::Prefix(Some(Value::Object(data))));
            };
            self.Skip();
            match self.Peek() {
                None => return Ok(PartialJson::Prefix(Some(Value::Object(data)))),
                Some(b':') => self.at += 1,
                _ => return Err(Invalid()),
            }
            let item = self.Read(depth)?;
            if let Some(value) = item.value {
                data.insert(key, value);
            }
            if !item.complete {
                return Ok(PartialJson::Prefix(Some(Value::Object(data))));
            }
            self.Skip();
            match self.Peek() {
                Some(b'}') => {
                    self.at += 1;
                    return Ok(PartialJson::Complete(Value::Object(data)));
                }
                Some(b',') => self.at += 1,
                None => return Ok(PartialJson::Prefix(Some(Value::Object(data)))),
                _ => return Err(Invalid()),
            }
        }
    }
    fn Array(&mut self, depth: usize) -> Result<PartialJson, Error> {
        self.at += 1;
        self.Skip();
        let mut data = Vec::new();
        if self.Peek() == Some(b']') {
            self.at += 1;
            return Ok(PartialJson::Complete(Value::Array(data)));
        }
        loop {
            let item = self.Read(depth)?;
            if let Some(value) = item.value {
                data.push(value);
            }
            if !item.complete {
                return Ok(PartialJson::Prefix(Some(Value::Array(data))));
            }
            self.Skip();
            match self.Peek() {
                Some(b']') => {
                    self.at += 1;
                    return Ok(PartialJson::Complete(Value::Array(data)));
                }
                Some(b',') => self.at += 1,
                None => return Ok(PartialJson::Prefix(Some(Value::Array(data)))),
                _ => return Err(Invalid()),
            }
        }
    }
}
pub fn ParsePartialJson(input: &str, limits: SchemaLimits) -> Result<PartialJson, Error> {
    if limits.maxDepth == 0
        || limits.maxDepth > 128
        || limits.maxNodes == 0
        || limits.maxNodes > 100_000
        || limits.maxBytes == 0
        || limits.maxBytes > 16 * 1024 * 1024
        || input.len() > limits.maxBytes
    {
        return Err(Limit());
    }
    let mut parser = Parser {
        input: input.as_bytes(),
        at: 0,
        nodes: 0,
        limit: limits,
    };
    let result = parser.Read(1)?;
    parser.Skip();
    if parser.at != input.len() {
        return Err(Invalid());
    }
    Ok(result)
}
