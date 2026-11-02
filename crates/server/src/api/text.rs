//! The contract's text kinds (ADR-014 section 4): a `Label` carries the raw string to send back
//! and the core's escaped form to display; `Content` carries raw bytes for the editor.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use ctxm_core::library::escaped;
use serde::{Deserialize, Serialize};

use super::ApiError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Label {
    raw: String,
    shown: String,
}

impl Label {
    pub fn of(text: &str) -> Self {
        Self {
            raw: text.to_string(),
            shown: escaped(text),
        }
    }

    pub fn raw(&self) -> &str {
        &self.raw
    }

    pub fn all<'a>(texts: impl IntoIterator<Item = &'a String>) -> Vec<Self> {
        texts.into_iter().map(|text| Self::of(text)).collect()
    }
}

/// Raw file bytes: `utf-8` text when they are UTF-8, else `base64`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Content {
    encoding: Encoding,
    text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Encoding {
    #[serde(rename = "utf-8")]
    Utf8,
    #[serde(rename = "base64")]
    Base64,
}

impl Content {
    pub fn of(bytes: &[u8]) -> Self {
        match std::str::from_utf8(bytes) {
            Ok(text) => Self {
                encoding: Encoding::Utf8,
                text: text.to_string(),
            },
            Err(_) => Self {
                encoding: Encoding::Base64,
                text: STANDARD.encode(bytes),
            },
        }
    }

    /// The bytes the content stands for; base64 that does not decode is a bad request.
    pub fn bytes(&self) -> Result<Vec<u8>, ApiError> {
        match self.encoding {
            Encoding::Utf8 => Ok(self.text.as_bytes().to_vec()),
            Encoding::Base64 => STANDARD.decode(&self.text).map_err(|error| {
                ApiError::bad_request(format!("the content is not valid base64: {error}"))
            }),
        }
    }
}

#[cfg(test)]
mod tests;
