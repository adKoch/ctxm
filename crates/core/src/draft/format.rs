//! The `.ctxm/draft/draft.toml` format: TOML a person can read, with a version number. Templates
//! keep the order they were added in; the own fragments' contents are stored as files beside it.
//!
//! ```toml
//! version = 2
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
//! table. Format 2 added the pins (REQ-010 D8). A draft without pins is written as format 1, so a
//! ctxm of before pins still reads it; one with pins as format 2, which such a ctxm reports as a
//! newer format rather than as an invalid file.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::error::DraftError;
use super::model::{Draft, OwnFragment};
use super::pins::{entries_of, pins_of, PinEntry};
use crate::history::own::OwnEntry;
use crate::library::escaped_keeping_lines;

/// The format a draft without pins is written in.
const FIRST_VERSION: u32 = 1;
/// The format that added the `[pins.<template>]` tables, written only when there is a pin.
const PINS_VERSION: u32 = 2;
const READ_VERSIONS: [u32; 2] = [FIRST_VERSION, PINS_VERSION];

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
    check_version_keys(&file)?;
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
    match READ_VERSIONS.contains(&found.version) {
        true => Ok(()),
        false => Err(DraftError::UnsupportedVersion(found.version)),
    }
}

/// The pins are read only from the format that added them, as the lock reads a key.
fn check_version_keys(file: &DraftFile) -> Result<(), DraftError> {
    if file.version < PINS_VERSION && !file.pins.is_empty() {
        let version = PINS_VERSION;
        return Err(DraftError::NeedsVersion {
            key: "pins",
            version,
        });
    }
    Ok(())
}

/// The parser quotes the untrusted text it read, so the message is escaped (ADR-008).
fn unreadable(message: &str) -> DraftError {
    DraftError::Unreadable(escaped_keeping_lines(message.trim_end()))
}

impl From<&Draft> for DraftFile {
    fn from(draft: &Draft) -> Self {
        let pins = entries_of(draft);
        Self {
            version: version_for(&pins),
            commit: draft.commit.clone(),
            templates: draft.templates.clone(),
            pins,
            values: draft.values.clone(),
            own: draft.own.iter().map(OwnEntry::from).collect(),
        }
    }
}

/// The oldest format that holds `pins`.
fn version_for(pins: &BTreeMap<String, PinEntry>) -> u32 {
    match pins.is_empty() {
        true => FIRST_VERSION,
        false => PINS_VERSION,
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
