//! The `.ctxm/draft/draft.toml` format: TOML a person can read, with a version number. Templates
//! keep the order they were added in; the own fragments' contents are stored as files beside it.
//!
//! ```toml
//! version = 1
//! commit = "0123abc"
//! templates = ["game-code", "nix"]
//!
//! [pins.nix]
//! version = "2.1-a"
//! commit = "0123456789abcdef0123456789abcdef01234567"
//!
//! [values]
//! lang = "gdscript"
//!
//! [[own]]
//! target = "CLAUDE.md"
//! merge_type = "markdown-merge"
//! render = false
//! ```
//!
//! `merge_type` is written only when the fragment has one. A pin has a `version` only when it
//! is a version pin (the lock's form, `../history/pin.rs`); a template without a pin has no
//! table, and the format version stays 1, which a ctxm of before pins reads as an unknown key.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::error::DraftError;
use super::model::{Draft, OwnFragment};
use super::pins::{entries_of, pins_of, PinEntry};
use crate::history::own::OwnEntry;
use crate::library::escaped_keeping_lines;

/// The one version written and read.
const FORMAT_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DraftFile {
    version: u32,
    commit: String,
    #[serde(default)]
    templates: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pins: BTreeMap<String, PinEntry>,
    #[serde(default)]
    values: BTreeMap<String, String>,
    #[serde(default)]
    own: Vec<OwnEntry>,
}

/// The `draft.toml` text of a draft, after the checks a read applies. Contents are not in it.
pub(super) fn render_draft(draft: &Draft) -> Result<String, DraftError> {
    draft.validate()?;
    toml::to_string(&DraftFile::from(draft)).map_err(|error| unreadable(&error.to_string()))
}

/// The draft a `draft.toml` text describes, checked, with every own fragment's content empty:
/// the contents are files of their own (`store.rs`).
pub(super) fn parse_draft(text: &str) -> Result<Draft, DraftError> {
    check_version(text)?;
    let file: DraftFile = toml::from_str(text).map_err(|error| unreadable(&error.to_string()))?;
    let draft = Draft::try_from(file)?;
    draft.validate()?;
    Ok(draft)
}

/// Read first and leniently, so a draft of a newer format that adds keys is reported as a newer
/// version, not as an invalid file.
fn check_version(text: &str) -> Result<(), DraftError> {
    #[derive(Deserialize)]
    struct VersionOnly {
        version: u32,
    }
    let found: VersionOnly =
        toml::from_str(text).map_err(|error| unreadable(&error.to_string()))?;
    match found.version {
        FORMAT_VERSION => Ok(()),
        other => Err(DraftError::UnsupportedVersion(other)),
    }
}

/// The parser quotes the untrusted text it read, so the message is escaped (ADR-008).
fn unreadable(message: &str) -> DraftError {
    DraftError::Unreadable(escaped_keeping_lines(message.trim_end()))
}

impl From<&Draft> for DraftFile {
    fn from(draft: &Draft) -> Self {
        Self {
            version: FORMAT_VERSION,
            commit: draft.commit.clone(),
            templates: draft.templates.clone(),
            pins: entries_of(draft),
            values: draft.values.clone(),
            own: draft.own.iter().map(OwnEntry::from).collect(),
        }
    }
}

impl TryFrom<DraftFile> for Draft {
    type Error = DraftError;

    fn try_from(file: DraftFile) -> Result<Self, DraftError> {
        let own = file.own.into_iter().map(fragment_of);
        Ok(Self {
            pins: pins_of(&file.templates, file.pins)?,
            templates: file.templates,
            values: file.values,
            commit: file.commit,
            own: own.collect::<Result<_, _>>()?,
        })
    }
}

fn fragment_of(entry: OwnEntry) -> Result<OwnFragment, DraftError> {
    let target = entry.target.clone();
    entry
        .into_fragment()
        .map_err(|merge_type| DraftError::UnknownMergeType { target, merge_type })
}
