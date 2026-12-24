// Explicit caller-supplied JSON schema normalization; no runtime type reflection.
use crate::Error;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SchemaLimits {
    pub maxDepth: usize,
    pub maxNodes: usize,
    pub maxRefExpansions: usize,
    pub maxBytes: usize,
}
impl Default for SchemaLimits {
    fn default() -> Self {
        Self {
            maxDepth: 64,
            maxNodes: 20_000,
            maxRefExpansions: 256,
            maxBytes: 2 * 1024 * 1024,
        }
    }
}

fn InvalidSchema() -> Error {
    Error::InvalidRequest("Invalid or unsupported strict JSON schema".into())
}
fn LimitSchema() -> Error {
    Error::InvalidRequest("Strict JSON schema exceeds configured limits".into())
}

pub(crate) fn CheckTree(schema: &Value, limits: SchemaLimits) -> Result<(), Error> {
    if limits.maxDepth == 0
        || limits.maxDepth > 128
        || limits.maxNodes == 0
        || limits.maxNodes > 100_000
        || limits.maxRefExpansions > 1024
        || limits.maxBytes == 0
        || limits.maxBytes > 16 * 1024 * 1024
    {
        return Err(LimitSchema());
    }
    let mut stack = vec![(schema, 1usize)];
    let mut nodes = 0usize;
    let mut bytes = 0usize;
    while let Some((value, depth)) = stack.pop() {
        nodes = nodes.checked_add(1).ok_or_else(LimitSchema)?;
        if depth > limits.maxDepth || nodes > limits.maxNodes {
            return Err(LimitSchema());
        }
        let size = match value {
            Value::Object(fields) => {
                for (key, child) in fields {
                    bytes = bytes.checked_add(key.len()).ok_or_else(LimitSchema)?;
                    if nodes.saturating_add(stack.len()) >= limits.maxNodes {
                        return Err(LimitSchema());
                    }
                    stack.push((child, depth + 1));
                }
                2
            }
            Value::Array(items) => {
                for child in items {
                    if nodes.saturating_add(stack.len()) >= limits.maxNodes {
                        return Err(LimitSchema());
                    }
                    stack.push((child, depth + 1));
                }
                2
            }
            Value::String(s) => s.len(),
            _ => 1,
        };
        bytes = bytes.checked_add(size).ok_or_else(LimitSchema)?;
        if bytes > limits.maxBytes {
            return Err(LimitSchema());
        }
    }
    if serde_json::to_vec(schema)?.len() > limits.maxBytes {
        return Err(LimitSchema());
    }
    Ok(())
}

struct Normalizer<'a> {
    root: &'a Value,
    limits: SchemaLimits,
    visits: usize,
    expansions: usize,
}
impl Normalizer<'_> {
    fn Visit(&mut self, schema: &mut Value, depth: usize) -> Result<(), Error> {
        self.visits = self.visits.checked_add(1).ok_or_else(LimitSchema)?;
        if depth > self.limits.maxDepth || self.visits > self.limits.maxNodes {
            return Err(LimitSchema());
        }
        let map = schema.as_object_mut().ok_or_else(InvalidSchema)?;
        for key in ["$defs", "definitions"] {
            if let Some(Value::Object(defs)) = map.get_mut(key) {
                for value in defs.values_mut() {
                    self.Visit(value, depth + 1)?;
                }
            }
        }
        if map.get("type").and_then(Value::as_str) == Some("object") {
            map.entry("additionalProperties")
                .or_insert(Value::Bool(false));
        }
        if let Some(Value::Object(properties)) = map.get_mut("properties") {
            let required = Value::Array(
                properties
                    .keys()
                    .map(|key| Value::String(key.clone()))
                    .collect(),
            );
            for value in properties.values_mut() {
                self.Visit(value, depth + 1)?;
            }
            map.insert("required".into(), required);
        }
        if let Some(value @ Value::Object(_)) = map.get_mut("items") {
            self.Visit(value, depth + 1)?;
        }
        if let Some(Value::Array(items)) = map.get_mut("anyOf") {
            for value in items {
                self.Visit(value, depth + 1)?;
            }
        }
        if map.get("allOf").is_some_and(|value| !value.is_array()) {
            return Err(InvalidSchema());
        }
        if let Some(Value::Array(mut items)) = map.remove("allOf") {
            for value in &mut items {
                self.Visit(value, depth + 1)?;
            }
            if items.len() == 1 {
                let item = items
                    .pop()
                    .and_then(|v| v.as_object().cloned())
                    .ok_or_else(InvalidSchema)?;
                for (key, value) in item {
                    map.insert(key, value);
                }
            } else {
                map.insert("allOf".into(), Value::Array(items));
            }
        }
        if map.get("default").is_some_and(Value::is_null) {
            map.remove("default");
        }
        if let Some(reference) = map.get("$ref") {
            let reference = reference.as_str().ok_or_else(InvalidSchema)?;
            if map.len() > 1 && !reference.is_empty() {
                self.expansions = self.expansions.checked_add(1).ok_or_else(LimitSchema)?;
                if self.expansions > self.limits.maxRefExpansions {
                    return Err(LimitSchema());
                }
                let path = reference.strip_prefix("#/").ok_or_else(InvalidSchema)?;
                // The pinned resolver traverses literal keys and never fetches external refs.
                let mut target = self.root;
                for key in path.split('/') {
                    target = target
                        .as_object()
                        .and_then(|obj| obj.get(key))
                        .ok_or_else(InvalidSchema)?;
                }
                let mut merged = target.as_object().ok_or_else(InvalidSchema)?.clone();
                for (key, value) in std::mem::take(map) {
                    merged.insert(key, value);
                }
                merged.remove("$ref");
                *schema = Value::Object(merged);
                CheckTree(schema, self.limits)?;
                self.Visit(schema, depth + 1)?;
            }
        }
        Ok(())
    }
}

fn DefinitionKey(reference: &str) -> Option<&str> {
    reference
        .strip_prefix("#/$defs/")
        .filter(|key| !key.is_empty() && !key.contains(['/', '~', '%']))
}

fn CanNormalize(value: &Value) -> bool {
    let Some(map) = value.as_object() else {
        return true;
    };
    if map
        .get("$ref")
        .and_then(Value::as_str)
        .is_some_and(|r| r != "#" && DefinitionKey(r).is_none())
        || map.contains_key("$id")
        || map.contains_key("$dynamicRef")
    {
        return false;
    }
    for (keyword, child) in map {
        match (keyword.as_str(), child) {
            ("$defs" | "properties", Value::Object(children)) => {
                if !children.values().all(CanNormalize) {
                    return false;
                }
            }
            ("items", Value::Object(_)) => {
                if !CanNormalize(child) {
                    return false;
                }
            }
            ("anyOf" | "oneOf", Value::Array(children)) => {
                if !children.iter().all(CanNormalize) {
                    return false;
                }
            }
            (
                "const" | "default" | "discriminator" | "enum" | "examples" | "required" | "type",
                _,
            ) => (),
            (_, Value::Object(_) | Value::Array(_)) => return false,
            _ => (),
        }
    }
    true
}

fn HasDisjointTags(schema: &Map<String, Value>, defs: &Map<String, Value>) -> bool {
    let Some(branches) = schema.get("oneOf").and_then(Value::as_array) else {
        return false;
    };
    let Some(discriminator) = schema.get("discriminator").and_then(Value::as_object) else {
        return false;
    };
    let Some(name) = discriminator.get("propertyName").and_then(Value::as_str) else {
        return false;
    };
    if branches.len() < 2 || schema.contains_key("anyOf") {
        return false;
    }
    let mut tags = BTreeMap::new();
    for branch in branches {
        let Some(branch) = branch.as_object().filter(|b| b.len() == 1) else {
            return false;
        };
        let Some(reference) = branch.get("$ref").and_then(Value::as_str) else {
            return false;
        };
        let Some(variant) = DefinitionKey(reference)
            .and_then(|k| defs.get(k))
            .and_then(Value::as_object)
        else {
            return false;
        };
        if variant.get("type").and_then(Value::as_str) != Some("object")
            || variant.contains_key("$ref")
        {
            return false;
        }
        if !variant
            .get("required")
            .and_then(Value::as_array)
            .is_some_and(|v| v.iter().any(|x| x.as_str() == Some(name)))
        {
            return false;
        }
        let Some(tag) = variant
            .get("properties")
            .and_then(Value::as_object)
            .and_then(|p| p.get(name))
            .and_then(Value::as_object)
        else {
            return false;
        };
        if tag.get("type").and_then(Value::as_str) != Some("string") || tag.contains_key("$ref") {
            return false;
        }
        let Some(text) = tag.get("const").and_then(Value::as_str) else {
            return false;
        };
        if tag.get("enum").is_some_and(|v| {
            v.as_array()
                .is_none_or(|a| a.len() != 1 || a[0].as_str() != Some(text))
        }) || tags.insert(text, reference).is_some()
        {
            return false;
        }
    }
    discriminator
        .get("mapping")
        .and_then(Value::as_object)
        .is_some_and(|mapping| {
            mapping.len() == tags.len()
                && tags.iter().all(|(tag, reference)| {
                    mapping.get(*tag).and_then(Value::as_str) == Some(*reference)
                })
        })
}

fn NormalizeUnions(value: &mut Value, defs: &Map<String, Value>, root: bool) {
    let Some(map) = value.as_object_mut() else {
        return;
    };
    if !root
        && HasDisjointTags(map, defs)
        && let Some(branches) = map.remove("oneOf")
    {
        map.insert("anyOf".into(), branches);
    }
    for (key, child) in map {
        match (key.as_str(), child) {
            ("$defs" | "properties", Value::Object(children)) => {
                for child in children.values_mut() {
                    NormalizeUnions(child, defs, false);
                }
            }
            ("items", child @ Value::Object(_)) => NormalizeUnions(child, defs, false),
            ("anyOf" | "oneOf", Value::Array(children)) => {
                for child in children {
                    NormalizeUnions(child, defs, false);
                }
            }
            _ => (),
        }
    }
}

/// Normalize a caller-provided schema using pinned SDK strict transformations.
/// No references are fetched; canonical object-key order is used for required fields.
pub fn NormalizeStrictJsonSchema(schema: &Value, limits: SchemaLimits) -> Result<Value, Error> {
    CheckTree(schema, limits)?;
    let mut result = schema.clone();
    Normalizer {
        root: schema,
        limits,
        visits: 0,
        expansions: 0,
    }
    .Visit(&mut result, 1)?;
    CheckTree(&result, limits)?;
    if let Some(defs) = result
        .get("$defs")
        .and_then(Value::as_object)
        .filter(|m| m.len() >= 2)
        && CanNormalize(&result)
    {
        let defs = defs.clone();
        NormalizeUnions(&mut result, &defs, true);
    }
    Ok(result)
}

pub trait OpenAIJsonSchema {
    fn JsonSchema() -> Value;
    fn SchemaName() -> &'static str;
}
