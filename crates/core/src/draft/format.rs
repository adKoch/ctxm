//! The `.ctxm/draft/draft.toml` format: TOML a person can read, with a version number. Templates
//! keep the order they were added in; the own fragments' contents are stored as files beside it.
//!
//! ```toml
//! version = 1
//! commit = "0123abc"
//! templates = ["game-code", "nix"]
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
//! `merge_type` is written only when the fragment has one.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::error::DraftError;
use super::model::{Draft, OwnFragment};
use crate::library::escaped_keeping_lines;
use crate::MergeType;

/// The one version written and read.
const FORMAT_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DraftFile {
    version: u32,
    commit: String,
    #[serde(default)]
    templates: Vec<String>,
    #[serde(default)]
    values: BTreeMap<String, String>,
    #[serde(default)]
    own: Vec<OwnEntry>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnEntry {
    target: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    merge_type: Option<String>,
    #[serde(default)]
    render: bool,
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
            values: draft.values.clone(),
            own: draft.own.iter().map(OwnEntry::from).collect(),
        }
    }
}

impl From<&OwnFragment> for OwnEntry {
    fn from(fragment: &OwnFragment) -> Self {
        Self {
            target: fragment.target.clone(),
            merge_type: fragment
                .merge_type
                .map(|merge_type| merge_type.name().to_string()),
            render: fragment.render,
        }
    }
}

impl TryFrom<DraftFile> for Draft {
    type Error = DraftError;

    fn try_from(file: DraftFile) -> Result<Self, DraftError> {
        let own = file.own.into_iter().map(OwnFragment::try_from);
        Ok(Self {
            templates: file.templates,
            values: file.values,
            commit: file.commit,
            own: own.collect::<Result<_, _>>()?,
        })
    }
}

impl TryFrom<OwnEntry> for OwnFragment {
    type Error = DraftError;

    fn try_from(entry: OwnEntry) -> Result<Self, DraftError> {
        Ok(Self {
            merge_type: parse_merge_type(&entry)?,
            target: entry.target,
            render: entry.render,
            content: Vec::new(),
        })
    }
}

fn parse_merge_type(entry: &OwnEntry) -> Result<Option<MergeType>, DraftError> {
    let Some(name) = &entry.merge_type else {
        return Ok(None);
    };
    name.parse()
        .map(Some)
        .map_err(|_| DraftError::UnknownMergeType {
            target: entry.target.clone(),
            merge_type: name.clone(),
        })
}
