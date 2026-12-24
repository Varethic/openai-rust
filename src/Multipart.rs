use crate::Error;
use reqwest::multipart::{Form, Part};
use std::fmt;

#[derive(Clone)]
enum Field {
    Text {
        name: String,
        value: String,
    },
    Typed {
        name: String,
        mime: String,
        bytes: Vec<u8>,
    },
    File {
        name: String,
        filename: String,
        mime: Option<String>,
        bytes: Vec<u8>,
    },
}

#[derive(Clone, Default)]
pub struct MultipartBody {
    fields: Vec<Field>,
    payloadBytes: usize,
}

impl fmt::Debug for MultipartBody {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("MultipartBody")
            .field("parts", &self.fields.len())
            .field("payloadBytes", &self.payloadBytes)
            .finish()
    }
}

fn CheckFieldName(name: &str) -> Result<(), Error> {
    if name.is_empty()
        || name.len() > 512
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"[]-._".contains(&b))
    {
        return Err(Error::InvalidRequest("Invalid multipart field name".into()));
    }
    Ok(())
}

fn CheckFilename(filename: &str) -> Result<(), Error> {
    if filename.is_empty()
        || filename.len() > 1024
        || filename.trim() != filename
        || filename == "."
        || filename == ".."
        || filename.contains(['/', '\\', ':'])
        || filename.chars().any(char::is_control)
    {
        return Err(Error::InvalidRequest(
            "Multipart filename must be a safe basename".into(),
        ));
    }
    Ok(())
}

impl MultipartBody {
    pub fn New() -> Self {
        Self::default()
    }

    fn AddSize(&mut self, size: usize) -> Result<(), Error> {
        let total = self
            .payloadBytes
            .checked_add(size)
            .ok_or_else(|| Error::InvalidRequest("Multipart size overflow".into()))?;
        if self.fields.len() >= 1024 || total > 128 * 1024 * 1024 {
            return Err(Error::InvalidRequest(
                "Multipart part or byte limit exceeded".into(),
            ));
        }
        self.payloadBytes = total;
        Ok(())
    }

    pub fn WithText(mut self, name: &str, value: &str) -> Result<Self, Error> {
        CheckFieldName(name)?;
        // Bound retained payload before copying text. Newlines within part
        // content are data, not header metadata.
        self.AddSize(
            name.len()
                .checked_add(value.len())
                .ok_or_else(|| Error::InvalidRequest("Multipart size overflow".into()))?,
        )?;
        self.fields.push(Field::Text {
            name: name.into(),
            value: value.into(),
        });
        Ok(self)
    }

    /// A typed non-file part with no filename (SDP or JSON).
    pub(crate) fn WithTypedPart(
        mut self,
        name: &str,
        mime: &str,
        bytes: &[u8],
    ) -> Result<Self, Error> {
        CheckFieldName(name)?;
        if mime.len() > 256
            || mime.trim() != mime
            || mime.chars().any(char::is_control)
            || Part::bytes(Vec::new()).mime_str(mime).is_err()
        {
            return Err(Error::InvalidRequest(
                "Invalid multipart content type".into(),
            ));
        }
        let length = name
            .len()
            .checked_add(mime.len())
            .and_then(|n| n.checked_add(bytes.len()))
            .ok_or_else(|| Error::InvalidRequest("Multipart size overflow".into()))?;
        self.AddSize(length)?;
        self.fields.push(Field::Typed {
            name: name.into(),
            mime: mime.into(),
            bytes: bytes.to_vec(),
        });
        Ok(self)
    }

    pub fn WithFile(
        mut self,
        name: &str,
        filename: &str,
        mime: Option<&str>,
        bytes: Vec<u8>,
    ) -> Result<Self, Error> {
        CheckFieldName(name)?;
        CheckFilename(filename)?;
        if let Some(mime) = mime
            && (mime.len() > 256
                || mime.trim() != mime
                || mime.chars().any(char::is_control)
                || Part::bytes(Vec::new()).mime_str(mime).is_err())
        {
            return Err(Error::InvalidRequest(
                "Invalid multipart content type".into(),
            ));
        }
        let length = name
            .len()
            .checked_add(filename.len())
            .and_then(|n| n.checked_add(bytes.len()))
            .and_then(|n| n.checked_add(mime.map(str::len).unwrap_or(0)))
            .ok_or_else(|| Error::InvalidRequest("Multipart size overflow".into()))?;
        self.AddSize(length)?;
        self.fields.push(Field::File {
            name: name.into(),
            filename: filename.into(),
            mime: mime.map(str::to_owned),
            bytes,
        });
        Ok(self)
    }

    pub(crate) fn UniqueText(&self, key: &str) -> Result<Option<&str>, Error> {
        let mut found = None;
        for field in &self.fields {
            match field {
                Field::Text { name, value } if name == key => {
                    if found.replace(value.as_str()).is_some() {
                        return Err(Error::InvalidRequest(
                            "Duplicate provider routing field".into(),
                        ));
                    }
                }
                Field::Typed { name, .. } | Field::File { name, .. } if name == key => {
                    return Err(Error::InvalidRequest(
                        "Provider routing field must be text".into(),
                    ));
                }
                _ => {}
            }
        }
        Ok(found)
    }

    pub fn PayloadBytes(&self) -> usize {
        self.payloadBytes
    }
    pub fn PartCount(&self) -> usize {
        self.fields.len()
    }

    pub(crate) fn Validate(&self, limit: usize) -> Result<(), Error> {
        if self.fields.is_empty() || self.payloadBytes > limit {
            return Err(Error::InvalidRequest(
                "Empty multipart body or upload byte limit exceeded".into(),
            ));
        }
        Ok(())
    }

    // Every retry constructs a fresh form from immutable owned byte parts.
    // Reqwest generates and escapes the content-disposition boundary/headers.
    pub(crate) fn BuildForm(&self, limit: usize) -> Result<Form, Error> {
        self.Validate(limit)?;
        let mut form = Form::new();
        for field in &self.fields {
            match field {
                Field::Text { name, value } => {
                    form = form.text(name.clone(), value.clone());
                }
                Field::Typed { name, mime, bytes } => {
                    let part = Part::bytes(bytes.clone()).mime_str(mime).map_err(|_| {
                        Error::InvalidRequest("Invalid multipart content type".into())
                    })?;
                    form = form.part(name.clone(), part);
                }
                Field::File {
                    name,
                    filename,
                    mime,
                    bytes,
                } => {
                    let mut part = Part::bytes(bytes.clone()).file_name(filename.clone());
                    if let Some(mime) = mime {
                        part = part.mime_str(mime).map_err(|_| {
                            Error::InvalidRequest("Invalid multipart content type".into())
                        })?;
                    }
                    form = form.part(name.clone(), part);
                }
            }
        }
        Ok(form)
    }
}
