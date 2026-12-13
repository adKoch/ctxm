//! The `.ctxm/draft/draft.toml` format: TOML a person can read, with a version number. Instances
//! keep the order they were added in; the own fragments' contents are stored as files beside it.
//!
//! Format 1 holds plain `templates = [...]` without pins. Format 2 adds `[pins.<template>]`
//! tables. Format 3 replaces `templates` and `pins` with `[[instances]]` tables holding per-instance
//! `presets`, optional `version`/`commit` pin, and instance-scoped `values` (REQ-014 §15). A draft
//! writes the oldest format that can represent it (1, 2, or 3), and reads 1, 2, and 3.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::error::DraftError;
use super::model::{Draft, OwnFragment};
use super::pins::{
    entries_of, instance_entries_of, instances_of, plain_instances_of, InstanceEntry, PinEntry,
};
use crate::history::own::OwnEntry;
use crate::library::escaped_keeping_lines;

/// The format a plain draft without pins is written in.
const FIRST_VERSION: u32 = 1;
/// The format that added `[pins.<template>]` tables.
const PINS_VERSION: u32 = 2;
/// The format that replaced `templates`/`pins` with `[[instances]]` (presets & scoped values).
const INSTANCES_VERSION: u32 = 3;
const READ_VERSIONS: [u32; 3] = [FIRST_VERSION, PINS_VERSION, INSTANCES_VERSION];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DraftFile {
    version: u32,
    commit: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    templates: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pins: BTreeMap<String, PinEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    instances: Vec<InstanceEntry>,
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

/// Keys are read only in the format versions that define them.
fn check_version_keys(file: &DraftFile) -> Result<(), DraftError> {
    if file.version < PINS_VERSION && !file.pins.is_empty() {
        return Err(DraftError::NeedsVersion {
            key: "pins",
            version: PINS_VERSION,
        });
    }
    if file.version < INSTANCES_VERSION && !file.instances.is_empty() {
        return Err(DraftError::NeedsVersion {
            key: "instances",
            version: INSTANCES_VERSION,
        });
    }
    if file.version >= INSTANCES_VERSION && !file.templates.is_empty() {
        return Err(DraftError::KeyReplaced {
            key: "templates",
            by: "instances",
            version: INSTANCES_VERSION,
        });
    }
    if file.version >= INSTANCES_VERSION && !file.pins.is_empty() {
        return Err(DraftError::KeyReplaced {
            key: "pins",
            by: "instances",
            version: INSTANCES_VERSION,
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
        let needs_v3 = draft
            .instances
            .iter()
            .any(|instance| !instance.presets.is_empty() || !instance.values.is_empty());
        if needs_v3 {
            return Self {
                version: INSTANCES_VERSION,
                commit: draft.commit.clone(),
                templates: Vec::new(),
                pins: BTreeMap::new(),
                instances: instance_entries_of(draft),
                values: draft.values.clone(),
                own: draft.own.iter().map(OwnEntry::from).collect(),
            };
        }
        let pins = entries_of(draft);
        let version = if pins.is_empty() {
            FIRST_VERSION
        } else {
            PINS_VERSION
        };
        Self {
            version,
            commit: draft.commit.clone(),
            templates: draft.instances.iter().map(|i| i.name.clone()).collect(),
            pins,
            instances: Vec::new(),
            values: draft.values.clone(),
            own: draft.own.iter().map(OwnEntry::from).collect(),
        }
    }
}

impl TryFrom<DraftFile> for Draft {
    type Error = DraftError;

    fn try_from(file: DraftFile) -> Result<Self, DraftError> {
        let instances = if file.version >= INSTANCES_VERSION {
            instances_of(file.instances)?
        } else {
            plain_instances_of(file.templates, file.pins)?
        };
        let own = file.own.into_iter().map(fragment_of);
        Ok(Self {
            instances,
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
