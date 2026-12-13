//! The `.ctxm/ctxm.lock` format: TOML a person can read, in a stable order, with a version
//! number (ADR-004). Templates keep the order they were added (the order the whole is flattened
//! in, REQ-009 §2.1); files are sorted by path, values by name.
//!
//! ```toml
//! version = 9
//! ctxm_version = "0.8.1"
//! folders = [".claude"]
//!
//! [values]
//! lang = "go"
//!
//! [defaults]
//! team = "core"
//!
//! [[templates]]
//! name = "docs"
//! source = "local"
//! version = "2.1-a"
//! commit = "0123456789abcdef0123456789abcdef01234567"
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
//! templates; the layer itself is in `.ctxm/own.toml` (`history/own/`). Version 7 added `[defaults]`,
//! the templates' variable defaults the own layer's rendered parts read (REQ-011 §3), written only
//! when there are some; an older lock reads as having none. Version 8 added a template's `version`:
//! with it the pin is that released version and `commit` the commit its release named, without it
//! the pin is the commit (`history/pin.rs`); every older lock reads as commit pins. Version 9 added
//! top-level `ctxm_version` and per-instance `presets` and `values` on `[[templates]]`, with
//! canonical `template(p1,p2)` labels in `[[files]].templates`.

mod convert;
mod versions;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::error::HistoryError;
use super::model::History;
use crate::library::escaped_keeping_lines;
use versions::{check_version, check_version_keys};

/// The version written.
const FORMAT_VERSION: u32 = 9;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LockFile {
    version: u32,
    /// Version 9: the ctxm binary version that wrote this lock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ctxm_version: Option<String>,
    /// Version 4: the folders the apply created, written only when there are some.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    folders: Vec<String>,
    #[serde(default)]
    values: BTreeMap<String, String>,
    /// Version 7: the template defaults the own layer's rendered parts read, written only when
    /// there are some.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    defaults: BTreeMap<String, String>,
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
    /// Version 8: the released version the template is pinned to; `None` for a commit pin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    version: Option<String>,
    commit: String,
    /// Version 9: ordered preset names applied to this instance, written only when non-empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    presets: Vec<String>,
    /// Version 9: instance-scoped variable values, written only when non-empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    values: BTreeMap<String, String>,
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
