//! The `.ctxm/ctxm.lock` format: TOML a person can read, in a stable order, with a version
//! number (ADR-004). Templates are sorted by name, files by path, values by name.
//!
//! ```toml
//! version = 2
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
//! conflicted = true
//! ```
//!
//! `conflicted` is written only when true. Version 2 added it; a version 1 lock, which has no
//! conflicted file, is still read.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::error::HistoryError;
use super::model::{AppliedTemplate, History, ManagedFile};
use crate::library::escaped_keeping_lines;
use crate::MergeType;

/// The version written.
const FORMAT_VERSION: u32 = 2;
/// Every version read: version 1 has no `conflicted` key.
const READ_VERSIONS: [u32; 2] = [1, FORMAT_VERSION];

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
    /// Version 2: an update left the file conflicted. Written only when true.
    #[serde(default, skip_serializing_if = "is_false")]
    conflicted: bool,
}

fn is_false(flag: &bool) -> bool {
    !*flag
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
    check_version_keys(&lock)?;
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
    if READ_VERSIONS.contains(&found.version) {
        return Ok(());
    }
    Err(HistoryError::UnsupportedVersion(found.version))
}

/// A version 1 lock never records a conflict: the key came with version 2.
fn check_version_keys(lock: &LockFile) -> Result<(), HistoryError> {
    let conflicted = lock.files.iter().any(|entry| entry.conflicted);
    if lock.version == 1 && conflicted {
        let message = "`conflicted` needs format version 2".to_string();
        return Err(HistoryError::Unreadable(message));
    }
    Ok(())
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
            conflicted: file.conflicted,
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
            conflicted: entry.conflicted,
        })
    }
}
