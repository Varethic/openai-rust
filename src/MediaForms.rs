use crate::{Error, Files::FileData, MultipartBody};
use serde_json::Value;

pub(crate) fn AddMediaFile(
    form: MultipartBody,
    name: &str,
    file: FileData,
) -> Result<MultipartBody, Error> {
    form.WithFile(
        name,
        &file.filename,
        file.mimeType
            .as_deref()
            .or(Some("application/octet-stream")),
        file.bytes,
    )
}

// Matches the pinned serializer's bracket syntax. Nulls are omitted from
// multipart, but JSON callers retain explicit JSON nulls.
fn FlattenPart(
    mut form: MultipartBody,
    name: &str,
    value: &Value,
    depth: u8,
) -> Result<MultipartBody, Error> {
    if depth > 32 {
        return Err(Error::InvalidRequest(
            "Multipart value nesting too deep".into(),
        ));
    }
    match value {
        Value::Null => Ok(form),
        Value::Bool(value) => form.WithText(name, if *value { "true" } else { "false" }),
        Value::Number(value) => form.WithText(name, &value.to_string()),
        Value::String(value) => form.WithText(name, value),
        Value::Array(items) => {
            let nested = format!("{name}[]");
            for item in items {
                form = FlattenPart(form, &nested, item, depth + 1)?;
            }
            Ok(form)
        }
        Value::Object(entries) => {
            for (key, value) in entries {
                form = FlattenPart(form, &format!("{name}[{key}]"), value, depth + 1)?;
            }
            Ok(form)
        }
    }
}

pub(crate) fn MediaForm(value: &Value) -> Result<MultipartBody, Error> {
    let fields = value
        .as_object()
        .ok_or_else(|| Error::InvalidRequest("Expected a media parameter object".into()))?;
    let mut form = MultipartBody::New();
    for (name, value) in fields {
        form = FlattenPart(form, name, value, 0)?;
    }
    Ok(form)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NonStreamingFlag {
    #[default]
    Omitted,
    ExplicitFalse,
}
impl NonStreamingFlag {
    pub(crate) fn WireValue(self) -> Option<bool> {
        match self {
            Self::Omitted => None,
            Self::ExplicitFalse => Some(false),
        }
    }
}
