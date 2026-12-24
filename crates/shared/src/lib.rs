use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Optional<T> {
    #[default]
    Missing,
    Null,
    Value(T),
}

impl<T> Optional<T> {
    pub fn IsMissing(&self) -> bool {
        matches!(self, Self::Missing)
    }

    pub fn AsValue(&self) -> Option<&T> {
        match self {
            Self::Value(value) => Some(value),
            _ => None,
        }
    }
}

impl<T: Serialize> Serialize for Optional<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Missing | Self::Null => serializer.serialize_none(),
            Self::Value(value) => value.serialize(serializer),
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Optional<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match Option::<T>::deserialize(deserializer)? {
            Some(value) => Self::Value(value),
            None => Self::Null,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(transparent)]
pub struct RequiredNullable<T>(pub Option<T>);

impl<'de, T: DeserializeOwned> Deserialize<'de> for RequiredNullable<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        if value.is_null() {
            return Ok(Self(None));
        }
        serde_json::from_value::<T>(value)
            .map(|value| Self(Some(value)))
            .map_err(serde::de::Error::custom)
    }
}

/// Request/response field which can be absent but is never explicitly null.
/// Use with serde default and skip_serializing_if="Omittable::IsMissing".
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Omittable<T> {
    #[default]
    Missing,
    Value(T),
}
impl<T> Omittable<T> {
    pub fn IsMissing(&self) -> bool {
        matches!(self, Self::Missing)
    }
    pub fn AsValue(&self) -> Option<&T> {
        match self {
            Self::Missing => None,
            Self::Value(value) => Some(value),
        }
    }
}
impl<T: Serialize> Serialize for Omittable<T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Missing => s.serialize_none(),
            Self::Value(v) => v.serialize(s),
        }
    }
}
impl<'de, T: DeserializeOwned> Deserialize<'de> for Omittable<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if value.is_null() {
            return Err(serde::de::Error::custom("Explicit null not allowed"));
        }
        serde_json::from_value(value)
            .map(Self::Value)
            .map_err(serde::de::Error::custom)
    }
}
