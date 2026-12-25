use super::{
    RouteWireLocation, ValidateRouteWire, WireFailure, WireValidation, WireValidationLimits,
};
use crate::{Error, RawResponse};
use serde::de::{self, DeserializeOwned, DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};
use std::{cell::Cell, fmt};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireRawJsonFailure {
    InvalidJson,
    DuplicateMember,
    Limit,
}

#[derive(Debug)]
pub enum WireRawError {
    Json(WireRawJsonFailure),
    Contract(WireFailure),
    Decode(Error),
}
impl fmt::Display for WireRawError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(kind) => write!(out, "Raw wire JSON {kind:?}"),
            Self::Contract(error) => write!(out, "{error}"),
            Self::Decode(error) => write!(out, "{error}"),
        }
    }
}
impl std::error::Error for WireRawError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(_) => None,
            Self::Contract(e) => Some(e),
            Self::Decode(e) => Some(e),
        }
    }
}

struct ParseState {
    limits: WireValidationLimits,
    nodes: Cell<usize>,
    failure: Cell<Option<WireRawJsonFailure>>,
}
struct Seed<'a> {
    state: &'a ParseState,
    depth: usize,
}
impl Seed<'_> {
    fn Child(&self) -> Seed<'_> {
        Seed {
            state: self.state,
            depth: self.depth + 1,
        }
    }
    fn Fail<E: de::Error>(&self, kind: WireRawJsonFailure) -> E {
        self.state.failure.set(Some(kind));
        // Do not include names, values or parser input in public error messages.
        E::custom("bounded raw wire JSON validation failed")
    }
}
impl<'de> DeserializeSeed<'de> for Seed<'_> {
    type Value = Value;
    fn deserialize<D: de::Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        let nodes = self.state.nodes.get().saturating_add(1);
        if nodes > self.state.limits.maxNodes || self.depth > self.state.limits.maxDepth {
            return Err(self.Fail(WireRawJsonFailure::Limit));
        }
        self.state.nodes.set(nodes);
        deserializer.deserialize_any(self)
    }
}
impl<'de> Visitor<'de> for Seed<'_> {
    type Value = Value;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("bounded JSON")
    }
    fn visit_unit<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_none<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_bool<E: de::Error>(self, v: bool) -> Result<Value, E> {
        Ok(Value::Bool(v))
    }
    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Value, E> {
        Ok(Value::Number(Number::from(v)))
    }
    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Value, E> {
        Ok(Value::Number(Number::from(v)))
    }
    fn visit_f64<E: de::Error>(self, v: f64) -> Result<Value, E> {
        Number::from_f64(v)
            .map(Value::Number)
            .ok_or_else(|| self.Fail(WireRawJsonFailure::InvalidJson))
    }
    fn visit_str<E: de::Error>(self, v: &str) -> Result<Value, E> {
        Ok(Value::String(v.to_owned()))
    }
    fn visit_string<E: de::Error>(self, v: String) -> Result<Value, E> {
        Ok(Value::String(v))
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut result = Vec::new();
        while let Some(child) = seq.next_element_seed(self.Child())? {
            result.push(child);
        }
        Ok(Value::Array(result))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut result = Map::new();
        while let Some(key) = map.next_key::<String>()? {
            if result.contains_key(&key) {
                return Err(self.Fail(WireRawJsonFailure::DuplicateMember));
            }
            let value = map.next_value_seed(self.Child())?;
            result.insert(key, value);
        }
        Ok(Value::Object(result))
    }
}

/// Strict bounded JSON from original wire bytes. Duplicate object members
/// (including escape-equivalent names), trailing values and malformed input
/// are refused before a lossy Serde Value projection.
pub fn ParseBoundedWireJson(
    bytes: &[u8],
    limits: WireValidationLimits,
) -> Result<Value, WireRawError> {
    if limits.maxDepth == 0
        || limits.maxDepth > 128
        || limits.maxNodes == 0
        || limits.maxNodes > 100_000
        || limits.maxBytes == 0
        || limits.maxBytes > 16 * 1024 * 1024
        || bytes.len() > limits.maxBytes
    {
        return Err(WireRawError::Json(WireRawJsonFailure::Limit));
    }
    let state = ParseState {
        limits,
        nodes: Cell::new(0),
        failure: Cell::new(None),
    };
    let mut deserializer = serde_json::Deserializer::from_slice(bytes);
    let value = Seed {
        state: &state,
        depth: 1,
    }
    .deserialize(&mut deserializer)
    .map_err(|_| {
        WireRawError::Json(
            state
                .failure
                .get()
                .unwrap_or(WireRawJsonFailure::InvalidJson),
        )
    })?;
    deserializer
        .end()
        .map_err(|_| WireRawError::Json(WireRawJsonFailure::InvalidJson))?;
    Ok(value)
}

pub struct WireTypedResponse<T> {
    pub value: T,
    pub validation: WireValidation,
}
impl<T> fmt::Debug for WireTypedResponse<T> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("WireTypedResponse")
            .field("validation", &self.validation)
            .finish_non_exhaustive()
    }
}

/// Validate the original bounded success response bytes against a caller-
/// selected pinned operation's result rule, then decode its Rust projection.
/// Retain the caller's RawResponse for exact header/body diagnostics. An
/// Incomplete validation is explicit, never promoted to Complete. This does not
/// choose the HTTP operation or assert request delivery/provider availability.
pub fn ValidateRawRouteResponse<T: DeserializeOwned>(
    operation: &str,
    raw: &RawResponse,
    limits: WireValidationLimits,
) -> Result<WireTypedResponse<T>, WireRawError> {
    let value = ParseBoundedWireJson(raw.Body(), limits)?;
    let validation = ValidateRouteWire(operation, RouteWireLocation::Result, &value, limits)
        .map_err(WireRawError::Contract)?;
    let typed = raw.Parse().map_err(WireRawError::Decode)?;
    Ok(WireTypedResponse {
        value: typed,
        validation,
    })
}
