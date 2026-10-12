//! Scenarios of TSK-013: the lock, the stored copies and the project files port.

mod collisions;
mod copies;
mod folders;
mod lock;
mod lock_versions;
pub(crate) mod memory_files;
mod messages;
mod plan;
mod refusals;
mod save;
mod update_save;

use crate::history::{AppliedTemplate, History, ManagedFile};
use crate::MergeType;

fn template(name: &str) -> AppliedTemplate {
    AppliedTemplate {
        name: name.to_string(),
        source: "local".to_string(),
        commit: "c0ffee1".to_string(),
    }
}

fn file(path: &str, merge_type: MergeType, has_base: bool) -> ManagedFile {
    ManagedFile {
        path: path.to_string(),
        template: "go".to_string(),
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
        files: vec![
            file(".claude/settings.json", MergeType::TomlMerge, false),
            file("CLAUDE.md", MergeType::MarkdownMerge, true),
        ],
        folders: vec![".claude".to_string()],
    }
}
