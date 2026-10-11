//! The `.ctxm/ctxm.lock` format: TOML a person can read, in a stable order, with a version
//! number (ADR-004). Templates are sorted by name, files by path, values by name.
//!
//! ```toml
//! version = 1
//!
//! [values]
//! lang = "go"
//!
//! [[templates]]
//! name = "rust"
//! source = "local"
//! commit = "0123abc"
//!
//! [[files]]
//! path = "CLAUDE.md"
//! template = "rust"
//! merge_type = "markdown-merge"
//! executable = false
//! base = true
//! ```

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::error::HistoryError;
use super::model::{AppliedTemplate, History, ManagedFile};
use crate::library::escaped_keeping_lines;
use crate::MergeType;

const FORMAT_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LockFile {
    version: u32,
    #[serde(default)]
    values: BTreeMap<String, String>,
    #[serde(default)]
    templates: Vec<LockTemplate>,
    #[serde(default)]
    files: Vec<LockEntry>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LockTemplate {
    name: String,
    source: String,
    commit: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LockEntry {
    path: String,
    template: String,
    merge_type: String,
    executable: bool,
    /// False when the apply created the file: there is no `base` copy.
    base: bool,
}

/// The lock text of a history, after the same checks a read applies.
pub fn render_lock(history: &History) -> Result<String, HistoryError> {
    history.validate()?;
    let lock = LockFile::from(history.clone().sorted());
    toml::to_string(&lock).map_err(|error| HistoryError::Unreadable(error.to_string()))
}

/// The history in a lock text, checked and in sorted order.
pub fn parse_lock(text: &str) -> Result<History, HistoryError> {
    check_version(text)?;
    let lock: LockFile = toml::from_str(text).map_err(|error| unreadable(text, &error))?;
    let history = History::try_from(lock)?;
    history.validate()?;
    Ok(history.sorted())
}

/// Read first and leniently, so a lock of a newer format that adds keys is reported as a newer
/// version, not as an invalid file.
fn check_version(text: &str) -> Result<(), HistoryError> {
    #[derive(Deserialize)]
    struct VersionOnly {
        version: u32,
    }
    let found: VersionOnly = toml::from_str(text).map_err(|error| unreadable(text, &error))?;
    match found.version {
        FORMAT_VERSION => Ok(()),
        other => Err(HistoryError::UnsupportedVersion(other)),
    }
}

/// The lock is untrusted text (a cloned repository), and the parser quotes what it finds, so the
/// message is escaped like every name from outside (ADR-008, ADR-014).
fn unreadable(text: &str, error: &toml::de::Error) -> HistoryError {
    let line = error
        .span()
        .map(|span| text[..span.start].matches('\n').count() + 1);
    let message = match line {
        Some(line) => format!("line {line}: {}", error.message()),
        None => error.message().to_string(),
    };
    HistoryError::Unreadable(escaped_keeping_lines(&message))
}

impl From<History> for LockFile {
    fn from(history: History) -> Self {
        Self {
            version: FORMAT_VERSION,
            values: history.values,
            templates: history.templates.into_iter().map(Into::into).collect(),
            files: history.files.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<AppliedTemplate> for LockTemplate {
    fn from(template: AppliedTemplate) -> Self {
        Self {
            name: template.name,
            source: template.source,
            commit: template.commit,
        }
    }
}

impl From<ManagedFile> for LockEntry {
    fn from(file: ManagedFile) -> Self {
        Self {
            path: file.path,
            template: file.template,
            merge_type: file.merge_type.name().to_string(),
            executable: file.executable,
            base: file.has_base,
        }
    }
}

impl TryFrom<LockFile> for History {
    type Error = HistoryError;

    fn try_from(lock: LockFile) -> Result<Self, HistoryError> {
        let files = lock
            .files
            .into_iter()
            .map(ManagedFile::try_from)
            .collect::<Result<_, _>>()?;
        Ok(Self {
            templates: lock.templates.into_iter().map(Into::into).collect(),
            values: lock.values,
            files,
        })
    }
}

impl From<LockTemplate> for AppliedTemplate {
    fn from(template: LockTemplate) -> Self {
        Self {
            name: template.name,
            source: template.source,
            commit: template.commit,
        }
    }
}

impl TryFrom<LockEntry> for ManagedFile {
    type Error = HistoryError;

    fn try_from(entry: LockEntry) -> Result<Self, HistoryError> {
        let merge_type = entry
            .merge_type
            .parse::<MergeType>()
            .map_err(|_| HistoryError::UnknownMergeType(entry.merge_type))?;
        Ok(Self {
            path: entry.path,
            template: entry.template,
            merge_type,
            executable: entry.executable,
            has_base: entry.base,
        })
    }
}
