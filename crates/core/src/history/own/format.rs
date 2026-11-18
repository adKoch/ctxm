//! The `.ctxm/own.toml` format, read first by its version as the lock is, and checked both ways:
//! a committed own layer is input from outside the program (ADR-008).

use serde::{Deserialize, Serialize};

use super::entry::OwnEntry;
use crate::draft::OwnFragment;
use crate::history::error::HistoryError;
use crate::history::layout::is_in_history_folder;
use crate::history::plan::{FileChange, WritePlan};
use crate::library::escaped_keeping_lines;

/// The one version written and read.
const FORMAT_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnLayerFile {
    version: u32,
    #[serde(default)]
    own: Vec<OwnEntry>,
}

pub(super) fn render_own_layer(own: &[OwnFragment]) -> Result<String, HistoryError> {
    check_targets(own)?;
    let file = OwnLayerFile {
        version: FORMAT_VERSION,
        own: own.iter().map(OwnEntry::from).collect(),
    };
    toml::to_string(&file).map_err(|error| unreadable(&error.to_string()))
}

/// The fragments `own.toml` describes, checked, each content empty.
pub(super) fn parse_own_layer(bytes: &[u8]) -> Result<Vec<OwnFragment>, HistoryError> {
    let text = std::str::from_utf8(bytes).map_err(|_| unreadable("the file is not UTF-8 text"))?;
    check_version(text)?;
    let file: OwnLayerFile =
        toml::from_str(text).map_err(|error| unreadable(&error.to_string()))?;
    let own = file.own.into_iter().map(fragment_of);
    let own = own.collect::<Result<Vec<_>, _>>()?;
    check_targets(&own)?;
    Ok(own)
}

fn check_version(text: &str) -> Result<(), HistoryError> {
    #[derive(Deserialize)]
    struct VersionOnly {
        version: u32,
    }
    let found: VersionOnly =
        toml::from_str(text).map_err(|error| unreadable(&error.to_string()))?;
    match found.version {
        FORMAT_VERSION => Ok(()),
        other => Err(unreadable(&format!(
            "format version {other}, which this ctxm cannot read"
        ))),
    }
}

fn fragment_of(entry: OwnEntry) -> Result<OwnFragment, HistoryError> {
    entry
        .into_fragment()
        .map_err(HistoryError::UnknownMergeType)
}

/// The rules a draft's targets follow (`Draft::validate`): a write plan's, none inside `.ctxm/`.
fn check_targets(own: &[OwnFragment]) -> Result<(), HistoryError> {
    let targets = own.iter().map(|fragment| fragment.target.as_str());
    WritePlan::new(targets.clone().map(FileChange::remove).collect())?;
    match targets.clone().find(|target| is_in_history_folder(target)) {
        Some(target) => Err(HistoryError::InsideHistoryFolder(target.to_string())),
        None => Ok(()),
    }
}

/// The parser quotes the untrusted text it read, so the message is escaped (ADR-008).
fn unreadable(message: &str) -> HistoryError {
    HistoryError::OwnLayerUnreadable(escaped_keeping_lines(message.trim_end()))
}
