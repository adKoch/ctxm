//! The `.ctxm/ctxm.lock` format: TOML a person can read, in a stable order, with a version
//! number (ADR-004). Templates keep the order they were added (the order the whole is flattened
//! in, REQ-009 §2.1); files are sorted by path, values by name.
//!
//! ```toml
//! version = 6
//! folders = [".claude"]
//!
//! [values]
//! lang = "go"
//!
//! [[templates]]
//! name = "docs"
//! source = "local"
//! commit = "0123abc"
//!
//! [[templates]]
//! name = "rust"
//! source = "local"
//! commit = "0123abc"
//!
//! [[files]]
//! path = "CLAUDE.md"
//! templates = ["rust", "docs", "."]
//! merge_type = "markdown-merge"
//! executable = false
//! base = true
//! base_executable = false
//! conflicted = true
//! ```
//!
//! `conflicted` is written only when true. Version 2 added it; a version 1 lock, which has no
//! conflicted file, is still read. Version 3 added `base_executable`, the flag of the file before
//! the first apply, written only with a base; a version 1 or 2 lock reads it as unknown. Version 4
//! added `folders`, the project folders the apply created, written only when there are some; an
//! older lock reads as having none, so its unapply leaves folders as they are. Version 5 replaced
//! `template` with `templates`, every template the file belongs to in the order they were applied
//! (ADR-022 §3); an older lock reads its one `template` as that list. Version 6 lets a file name
//! the project's own layer by its mark, `.` (`OWN_LAYER`, REQ-009 §2a.8), always after its
//! templates; the layer itself is in `.ctxm/own.toml` (`history/own/`).

mod convert;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::error::HistoryError;
use super::model::History;
use crate::library::{escaped_keeping_lines, OWN_LAYER};

/// The version written.
const FORMAT_VERSION: u32 = 6;
/// Every version read: version 1 has no `conflicted` key, versions 1 and 2 no `base_executable`,
/// versions 1 to 3 no `folders`, versions 1 to 4 have `template` where 5 has `templates`,
/// versions 1 to 5 no own layer.
const READ_VERSIONS: [u32; 6] = [1, 2, 3, 4, 5, FORMAT_VERSION];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LockFile {
    version: u32,
    /// Version 4: the folders the apply created, written only when there are some.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    folders: Vec<String>,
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
    /// Versions 1 to 4: the one template of the file. Never written.
    #[serde(default, skip_serializing)]
    template: Option<String>,
    /// Version 5: the templates of the file, in the order they were applied.
    #[serde(default)]
    templates: Vec<String>,
    merge_type: String,
    executable: bool,
    /// False when the apply created the file: there is no `base` copy.
    base: bool,
    /// Version 3: the flag of the file before the first apply, written only with a base.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    base_executable: Option<bool>,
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

/// The history in a lock text, checked and in the order the lock keeps it.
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

/// Each key is read only from the versions that have it.
fn check_version_keys(lock: &LockFile) -> Result<(), HistoryError> {
    check_added_keys(lock)?;
    check_replaced_template(lock)
}

/// A key is read only from the version that added it: `conflicted` from 2, `base_executable`
/// from 3, `folders` from 4, `templates` from 5, the own layer's mark from 6.
fn check_added_keys(lock: &LockFile) -> Result<(), HistoryError> {
    let any_file = |has: fn(&LockEntry) -> bool| lock.files.iter().any(has);
    let own_layer = |entry: &LockEntry| entry.templates.iter().any(|name| name == OWN_LAYER);
    let added = [
        ("conflicted", 2, any_file(|entry| entry.conflicted)),
        (
            "base_executable",
            3,
            any_file(|entry| entry.base_executable.is_some()),
        ),
        ("folders", 4, !lock.folders.is_empty()),
        (
            "templates",
            5,
            any_file(|entry| !entry.templates.is_empty()),
        ),
        (OWN_LAYER, 6, lock.files.iter().any(own_layer)),
    ];
    let early = added
        .into_iter()
        .find(|&(_, since, present)| present && lock.version < since);
    match early {
        Some((key, since, _)) => Err(needs_version(key, since)),
        None => Ok(()),
    }
}

/// Version 5 lists a file's templates in `templates`; the single `template` of older versions
/// is not read beside it, so a file never has two answers.
fn check_replaced_template(lock: &LockFile) -> Result<(), HistoryError> {
    let single = lock.files.iter().any(|entry| entry.template.is_some());
    if lock.version >= 5 && single {
        let message = "`template` is replaced by `templates` from format version 5";
        return Err(HistoryError::Unreadable(message.to_string()));
    }
    Ok(())
}

fn needs_version(key: &str, version: u32) -> HistoryError {
    HistoryError::Unreadable(format!("`{key}` needs format version {version}"))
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
