//! Scenarios of TSK-013: the lock, the stored copies and the project files port.

mod collisions;
mod copies;
mod folders;
mod instances;
mod lock;
mod lock_defaults;
mod lock_order;
mod lock_templates;
mod lock_v9;
mod lock_versions;
pub(crate) mod memory_files;
mod messages;
mod own_layer;
mod pin_releases;
pub(crate) mod pin_support;
mod plan;
pub(crate) mod plan_clash_support;
mod refusals;
mod save;
mod update_save;
mod version_pins;

use crate::history::{render_lock, AppliedTemplate, History, ManagedFile, TemplatePin};
use crate::MergeType;

fn template(name: &str) -> AppliedTemplate {
    AppliedTemplate::plain(
        name.to_string(),
        "local".to_string(),
        TemplatePin::Commit("c0ffee1".to_string()),
    )
}

fn file(path: &str, merge_type: MergeType, has_base: bool) -> ManagedFile {
    ManagedFile {
        path: path.to_string(),
        templates: vec!["go".to_string()],
        merge_type,
        executable: false,
        has_base,
        base_executable: has_base.then_some(false),
        conflicted: false,
    }
}

/// A project that applied `go` at commit `c0ffee1` with `lang = "go"`: CLAUDE.md existed before,
/// settings.json did not.
fn applied_history() -> History {
    History {
        templates: vec![template("go")],
        values: [("lang".to_string(), "go".to_string())].into(),
        defaults: Default::default(),
        files: vec![
            file(".claude/settings.json", MergeType::TomlMerge, false),
            file("CLAUDE.md", MergeType::MarkdownMerge, true),
        ],
        folders: vec![".claude".to_string()],
    }
}

/// Downgrades a v9 lock text to an older format version by replacing `version = 9` and stripping
/// `ctxm_version` (added in format 9).
pub(super) fn as_older_format(text: &str, version: u32) -> String {
    let ctxm_line = format!("ctxm_version = \"{}\"\n", env!("CARGO_PKG_VERSION"));
    text.replace("version = 9", &format!("version = {version}"))
        .replace(&ctxm_line, "")
}

/// The lock of `applied_history` as an older format version wrote it: one `template` per file.
fn older_lock(version: u32) -> String {
    as_older_format(&render_lock(&applied_history()).unwrap(), version)
        .replace("templates = [\"go\"]", "template = \"go\"")
}
