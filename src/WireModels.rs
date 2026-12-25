use crate::{
    Error,
    Structured::{CheckTree, SchemaLimits},
    WireContract::{ParseBoundedWireJson, WireRawError, WireValidationLimits},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Map, Value};
use std::{collections::BTreeSet, fmt};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WireFieldAlias {
    pub attribute: String,
    pub wire: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WireAliasRecord {
    pub pointer: String,
    pub acceptAttributeName: bool,
    pub fields: Vec<WireFieldAlias>,
}
#[derive(Clone, Default)]
pub struct WireAliasPlan {
    records: Vec<WireAliasRecord>,
}
impl fmt::Debug for WireAliasPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WireAliasPlan")
            .field("records", &self.records.len())
            .finish_non_exhaustive()
    }
}
#[derive(Debug)]
pub enum WireModelError {
    Raw(WireRawError),
    Limit,
    InvalidAliasPlan,
    AliasTargetNotObject,
    ProjectionUnavailable,
    Typed(Error),
}
impl fmt::Display for WireModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Raw(error) => write!(f, "{error}"),
            Self::Limit => f.write_str("Wire model exceeds configured limits"),
            Self::InvalidAliasPlan => f.write_str("Invalid wire alias plan"),
            Self::AliasTargetNotObject => f.write_str("Wire alias target is not an object"),
            Self::ProjectionUnavailable => {
                f.write_str("Wire model typed projection is unavailable")
            }
            Self::Typed(error) => write!(f, "{error}"),
        }
    }
}
impl std::error::Error for WireModelError {}
fn ValidPointer(pointer: &str) -> bool {
    if pointer.is_empty() {
        return true;
    }
    if !pointer.starts_with('/') || pointer.len() > 4096 || pointer.chars().any(char::is_control) {
        return false;
    }
    let mut remaining = pointer.as_bytes();
    while let Some(i) = remaining.iter().position(|b| *b == b'~') {
        if i + 1 >= remaining.len() || !matches!(remaining[i + 1], b'0' | b'1') {
            return false;
        }
        remaining = &remaining[i + 2..];
    }
    true
}
fn ValidName(name: &str) -> bool {
    !name.is_empty() && name.len() <= 4096 && !name.chars().any(char::is_control)
}
impl WireAliasPlan {
    pub fn New(records: Vec<WireAliasRecord>) -> Result<Self, WireModelError> {
        if records.len() > 1024 {
            return Err(WireModelError::InvalidAliasPlan);
        }
        let mut pointers = BTreeSet::new();
        let mut count = 0usize;
        for record in &records {
            if !ValidPointer(&record.pointer) || !pointers.insert(record.pointer.as_str()) {
                return Err(WireModelError::InvalidAliasPlan);
            }
            let mut attrs = BTreeSet::new();
            let mut wires = BTreeSet::new();
            count = count.saturating_add(record.fields.len());
            if count > 4096
                || !record.fields.iter().all(|field| {
                    ValidName(&field.attribute)
                        && ValidName(&field.wire)
                        && attrs.insert(field.attribute.as_str())
                        && wires.insert(field.wire.as_str())
                })
            {
                return Err(WireModelError::InvalidAliasPlan);
            }
        }
        let mut records = records;
        records.sort_by_key(|record| record.pointer.bytes().filter(|b| *b == b'/').count());
        Ok(Self { records })
    }
    pub fn Apply(
        &self,
        raw: &Value,
        limits: WireValidationLimits,
    ) -> Result<Value, WireModelError> {
        Check(raw, limits)?;
        let mut value = raw.clone();
        for record in &self.records {
            let Some(target) = value.pointer_mut(&record.pointer) else {
                continue;
            };
            let object = target
                .as_object_mut()
                .ok_or(WireModelError::AliasTargetNotObject)?;
            let protected = record
                .fields
                .iter()
                .map(|field| field.wire.as_str())
                .collect::<BTreeSet<_>>();
            for field in &record.fields {
                if field.attribute == field.wire || protected.contains(field.attribute.as_str()) {
                    continue;
                }
                if object.contains_key(&field.wire) {
                    object.remove(&field.attribute);
                } else if record.acceptAttributeName
                    && let Some(v) = object.remove(&field.attribute)
                {
                    object.insert(field.wire.clone(), v);
                }
            }
        }
        Check(&value, limits)?;
        Ok(value)
    }
}
fn Check(value: &Value, limits: WireValidationLimits) -> Result<(), WireModelError> {
    if CheckTree(
        value,
        SchemaLimits {
            maxDepth: limits.maxDepth,
            maxNodes: limits.maxNodes,
            maxBytes: limits.maxBytes,
            ..SchemaLimits::default()
        },
    )
    .is_err()
    {
        return Err(WireModelError::Limit);
    }
    let bytes = serde_json::to_vec(value).map_err(|_| WireModelError::Limit)?;
    if bytes.len() > limits.maxBytes {
        return Err(WireModelError::Limit);
    }
    Ok(())
}
#[derive(Clone, Copy)]
pub enum WirePresence<'a> {
    Missing,
    Null,
    Value(&'a Value),
}
impl fmt::Debug for WirePresence<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Missing => "Missing",
            Self::Null => "Null",
            Self::Value(_) => "Value(..)",
        })
    }
}
impl<'a> WirePresence<'a> {
    pub fn AsValue(self) -> Option<&'a Value> {
        match self {
            Self::Value(value) => Some(value),
            _ => None,
        }
    }
}
// Loose native projection keeps invalid or unrecognized values in the separately accessible immutable wire record.
pub struct WireModelRecord<T> {
    original: Value,
    bytes: Option<Vec<u8>>,
    projection: Value,
    typed: Result<T, Error>,
}
impl<T> fmt::Debug for WireModelRecord<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WireModelRecord")
            .field("typed", &self.typed.is_ok())
            .field("hasOriginalBytes", &self.bytes.is_some())
            .finish_non_exhaustive()
    }
}
impl<T: DeserializeOwned> WireModelRecord<T> {
    pub fn FromBytes(
        bytes: &[u8],
        plan: &WireAliasPlan,
        limits: WireValidationLimits,
    ) -> Result<Self, WireModelError> {
        let raw = ParseBoundedWireJson(bytes, limits).map_err(WireModelError::Raw)?;
        Self::Build(raw, Some(bytes.to_vec()), plan, limits)
    }
    pub fn FromValue(
        value: Value,
        plan: &WireAliasPlan,
        limits: WireValidationLimits,
    ) -> Result<Self, WireModelError> {
        Self::Build(value, None, plan, limits)
    }
    fn Build(
        raw: Value,
        bytes: Option<Vec<u8>>,
        plan: &WireAliasPlan,
        limits: WireValidationLimits,
    ) -> Result<Self, WireModelError> {
        let projection = plan.Apply(&raw, limits)?;
        let typed = serde_json::from_value(projection.clone()).map_err(Error::from);
        Ok(Self {
            original: raw,
            bytes,
            projection,
            typed,
        })
    }
    pub fn Typed(&self) -> Result<&T, &Error> {
        self.typed.as_ref()
    }
    pub fn Raw(&self) -> &Value {
        &self.original
    }
    pub fn OriginalBytes(&self) -> Option<&[u8]> {
        self.bytes.as_deref()
    }
    pub fn EffectiveWire(&self) -> &Value {
        &self.projection
    }
    pub fn Presence(&self, pointer: &str) -> WirePresence<'_> {
        match self.original.pointer(pointer) {
            None => WirePresence::Missing,
            Some(Value::Null) => WirePresence::Null,
            Some(value) => WirePresence::Value(value),
        }
    }
    pub fn EffectivePresence(&self, pointer: &str) -> WirePresence<'_> {
        match self.projection.pointer(pointer) {
            None => WirePresence::Missing,
            Some(Value::Null) => WirePresence::Null,
            Some(value) => WirePresence::Value(value),
        }
    }
    pub fn Extras(
        &self,
        objectPointer: &str,
        known: &[&str],
    ) -> Result<Map<String, Value>, WireModelError> {
        if known.len() > 4096 || !ValidPointer(objectPointer) {
            return Err(WireModelError::InvalidAliasPlan);
        }
        let object = self
            .original
            .pointer(objectPointer)
            .and_then(Value::as_object)
            .ok_or(WireModelError::AliasTargetNotObject)?;
        let known = known.iter().copied().collect::<BTreeSet<_>>();
        Ok(object
            .iter()
            .filter(|(key, _)| !known.contains(key.as_str()))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect())
    }
    pub fn IntoTyped(self) -> Result<T, Error> {
        self.typed
    }
}
impl<T: DeserializeOwned + Serialize> WireModelRecord<T> {
    pub fn TypedWire(&self) -> Result<Value, WireModelError> {
        self.typed
            .as_ref()
            .map_err(|_| WireModelError::ProjectionUnavailable)
            .and_then(|value| {
                serde_json::to_value(value).map_err(|e| WireModelError::Typed(Error::from(e)))
            })
    }
}
