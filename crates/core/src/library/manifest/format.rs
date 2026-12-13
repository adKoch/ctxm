//! The manifest format version (`[template] format`).

use crate::library::error::LibraryError;

/// The manifest format version of a `template.toml` (`[template] format`).
/// Format `1` (the default when omitted) keeps literal `entry.target` semantics; format `2`
/// renders `entry.target` with MiniJinja and allows `[presets.<name>]` tables.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TemplateFormat {
    #[default]
    V1,
    V2,
}

impl TemplateFormat {
    /// Parses a `[template] format` integer. Only `1` and `2` are supported.
    pub fn from_number(number: i64) -> Option<Self> {
        match number {
            1 => Some(Self::V1),
            2 => Some(Self::V2),
            _ => None,
        }
    }

    /// The integer written in `[template] format`.
    pub fn number(self) -> u8 {
        match self {
            Self::V1 => 1,
            Self::V2 => 2,
        }
    }

    /// Whether entries from a template of this format render `entry.target` with MiniJinja.
    pub fn renders_targets(self) -> bool {
        matches!(self, Self::V2)
    }

    pub(super) fn parse_optional(template: &str, raw: Option<i64>) -> Result<Self, LibraryError> {
        let Some(number) = raw else {
            return Ok(Self::V1);
        };
        Self::from_number(number).ok_or_else(|| LibraryError::UnsupportedFormat {
            template: template.to_string(),
            format: number,
        })
    }
}
