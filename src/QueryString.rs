//! Explicit ordered nested query serialization matching the pinned SDK's
//! portable mapping/list/primitive wire behavior. No implicit network call.
use crate::Error;
use serde_json::Number;

#[derive(Clone, PartialEq)]
pub enum QueryValue {
    Null,
    Bool(bool),
    Number(Number),
    Text(String),
    Array(Vec<QueryValue>),
    Object(Vec<(String, QueryValue)>),
}
impl std::fmt::Debug for QueryValue {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("QueryValue { .. }")
    }
}
impl From<&str> for QueryValue {
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}
impl From<String> for QueryValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}
impl From<bool> for QueryValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}
impl From<i64> for QueryValue {
    fn from(value: i64) -> Self {
        Self::Number(value.into())
    }
}
impl From<u64> for QueryValue {
    fn from(value: u64) -> Self {
        Self::Number(value.into())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArrayFormat {
    Comma,
    #[default]
    Repeat,
    Brackets,
    Indices,
}
impl TryFrom<&str> for ArrayFormat {
    type Error = Error;
    fn try_from(value: &str) -> Result<Self, Error> {
        match value {
            "comma" => Ok(Self::Comma),
            "repeat" => Ok(Self::Repeat),
            "brackets" => Ok(Self::Brackets),
            "indices" => Ok(Self::Indices),
            _ => Err(Error::InvalidRequest(
                "Unknown array_format value; choose from comma, repeat, brackets, indices".into(),
            )),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NestedFormat {
    #[default]
    Brackets,
    Dots,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QueryString {
    pub arrayFormat: ArrayFormat,
    pub nestedFormat: NestedFormat,
}
struct Budget {
    nodes: usize,
    bytes: usize,
}
const MaxNodes: usize = 10_000;
const MaxBytes: usize = 1_048_576;
const MaxDepth: usize = 64;
fn Limit() -> Error {
    Error::InvalidRequest("Structured query exceeds configured complexity bound".into())
}
fn Atom(value: &QueryValue) -> Result<Option<String>, Error> {
    Ok(match value {
        QueryValue::Null => None,
        QueryValue::Bool(v) => Some(v.to_string()),
        QueryValue::Number(v) => Some(v.to_string()),
        QueryValue::Text(v) if v.len() > MaxBytes => return Err(Limit()),
        QueryValue::Text(v) => Some(v.clone()),
        _ => {
            return Err(Error::InvalidRequest(
                "Comma query arrays require primitive values".into(),
            ));
        }
    })
}
fn Append(
    pairs: &mut Vec<(String, String)>,
    budget: &mut Budget,
    key: &str,
    value: String,
) -> Result<(), Error> {
    budget.bytes = budget
        .bytes
        .checked_add(key.len())
        .and_then(|n| n.checked_add(value.len()))
        .ok_or_else(Limit)?;
    if budget.bytes > MaxBytes {
        return Err(Limit());
    }
    pairs.push((key.to_owned(), value));
    Ok(())
}
impl QueryString {
    fn Walk(
        &self,
        key: &str,
        value: &QueryValue,
        depth: usize,
        budget: &mut Budget,
        out: &mut Vec<(String, String)>,
    ) -> Result<(), Error> {
        budget.nodes = budget.nodes.checked_add(1).ok_or_else(Limit)?;
        if depth > MaxDepth || budget.nodes > MaxNodes || key.len() > MaxBytes {
            return Err(Limit());
        }
        match value {
            QueryValue::Object(items) => {
                for (name, v) in items {
                    if name.len() > MaxBytes - key.len() {
                        return Err(Limit());
                    }
                    let next = match self.nestedFormat {
                        NestedFormat::Dots => format!("{key}.{name}"),
                        NestedFormat::Brackets => format!("{key}[{name}]"),
                    };
                    self.Walk(&next, v, depth + 1, budget, out)?;
                }
            }
            QueryValue::Array(items) if self.arrayFormat == ArrayFormat::Comma => {
                let mut pieces = vec![];
                let mut bytes = 0usize;
                for v in items {
                    budget.nodes = budget.nodes.checked_add(1).ok_or_else(Limit)?;
                    if budget.nodes > MaxNodes {
                        return Err(Limit());
                    }
                    if let Some(atom) = Atom(v)? {
                        bytes = bytes
                            .checked_add(atom.len())
                            .and_then(|v| v.checked_add(1))
                            .ok_or_else(Limit)?;
                        if bytes > MaxBytes {
                            return Err(Limit());
                        }
                        pieces.push(atom);
                    }
                }
                Append(out, budget, key, pieces.join(","))?;
            }
            QueryValue::Array(items) => {
                for (i, v) in items.iter().enumerate() {
                    match self.arrayFormat {
                        ArrayFormat::Repeat => self.Walk(key, v, depth + 1, budget, out)?,
                        ArrayFormat::Brackets => {
                            self.Walk(&format!("{key}[]"), v, depth + 1, budget, out)?
                        }
                        ArrayFormat::Indices => {
                            self.Walk(&format!("{key}[{i}]"), v, depth + 1, budget, out)?
                        }
                        ArrayFormat::Comma => unreachable!("comma handled before recursive arrays"),
                    }
                }
            }
            _ => {
                if let Some(atom) = Atom(value)? {
                    Append(out, budget, key, atom)?;
                }
            }
        }
        Ok(())
    }
    pub fn Items(&self, params: &[(String, QueryValue)]) -> Result<Vec<(String, String)>, Error> {
        let mut out = vec![];
        let mut budget = Budget { nodes: 0, bytes: 0 };
        for (key, v) in params {
            self.Walk(key, v, 0, &mut budget, &mut out)?;
        }
        Ok(out)
    }
    /// RFC-style percent encoding with the pinned Python urlencode/quote_plus
    /// treatment of ASCII space and unreserved characters.
    pub fn Stringify(&self, params: &[(String, QueryValue)]) -> Result<String, Error> {
        let pairs = self.Items(params)?;
        let mut out = String::new();
        fn Encode(out: &mut String, v: &str) {
            const HEX: &[u8; 16] = b"0123456789ABCDEF";
            for b in v.bytes() {
                if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                    out.push(char::from(b));
                } else if b == b' ' {
                    out.push('+');
                } else {
                    out.push('%');
                    out.push(char::from(HEX[(b >> 4) as usize]));
                    out.push(char::from(HEX[(b & 15) as usize]));
                }
            }
        }
        for (i, (key, value)) in pairs.iter().enumerate() {
            if i > 0 {
                out.push('&');
            }
            Encode(&mut out, key);
            out.push('=');
            Encode(&mut out, value);
            if out.len() > MaxBytes {
                return Err(Limit());
            }
        }
        Ok(out)
    }
}
