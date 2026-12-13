//! Scenarios of TSK-014: planning an apply against an in-memory library and project.

mod adding;
mod applying;
mod attribution;
mod attribution_merge_types;
mod code_marks;
mod identity;
mod instances;
mod instances_scoped;
mod pinned;
mod pinned_added;
mod pinned_refusals;
mod plan_clashes;
mod refusals;
mod shapes;
mod target_rendering;
mod variables;

use std::collections::BTreeMap;

use crate::history::tests::memory_files::MemoryProject;
use crate::library::tests::memory_store::MemoryStore;

use crate::apply::{ApplyError, ApplyPlan, ApplyRequest, PlannedFile};
use crate::history::ProjectFiles;
use crate::library::tests::apply_at_commit::plan_first_in_any_commit;
use crate::rendering::ProjectBuiltins;

/// Two Markdown fragments onto CLAUDE.md, the second rendered, and a new settings file.
const GO_TEMPLATE: &str = r#"
[variables]
lang = "rust"

[[entry]]
fragment = "claude/workflow.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "claude/language.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
render = true

[[entry]]
fragment = "claude/settings.json"
target = ".claude/settings.json"
"#;

fn go_library() -> MemoryStore {
    MemoryStore::default()
        .with_template("go", GO_TEMPLATE)
        .with_fragment_bytes("claude/workflow.md", b"# Workflow\n\nPlan first.\n")
        .with_fragment_bytes("claude/language.md", b"# Mine\n\nWritten in {{ lang }}.\n")
        .with_fragment_bytes("claude/settings.json", b"{}\n")
}

fn project_with_claude_md() -> MemoryProject {
    MemoryProject::default().with_file("CLAUDE.md", "# Mine\n\nMy notes.\n")
}

fn values(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    let owned = pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()));
    owned.collect()
}

fn builtins() -> ProjectBuiltins {
    ProjectBuiltins {
        name: "demo".to_string(),
        path: "/work/demo".to_string(),
    }
}

/// Plans template `template` with `values`, pinned at `local`, commit `c0ffee1`.
fn plan_template(
    library: &MemoryStore,
    project: &dyn ProjectFiles,
    template_and_values: (&str, &BTreeMap<String, String>),
) -> Result<ApplyPlan, ApplyError> {
    let (template, values) = template_and_values;
    let project_builtins = builtins();
    let request = ApplyRequest {
        template,
        source: "local",
        commit: "c0ffee1",
        values,
        project: &project_builtins,
    };
    plan_first_in_any_commit(library, project, &request)
}

/// Plans `go` with `lang = go`.
fn plan_go(library: &MemoryStore, project: &dyn ProjectFiles) -> Result<ApplyPlan, ApplyError> {
    plan_template(library, project, ("go", &values(&[("lang", "go")])))
}

fn file<'a>(plan: &'a ApplyPlan, path: &str) -> &'a PlannedFile {
    let found = plan.files().iter().find(|file| file.path == path);
    found.unwrap_or_else(|| panic!("no planned file {path}"))
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}
