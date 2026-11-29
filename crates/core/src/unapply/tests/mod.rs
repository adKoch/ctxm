//! Scenarios of TSK-034: planning an unapply of a project applied from an in-memory library,
//! with local edits.

mod defaults_kept;
mod everything;
mod flag;
mod folders;
mod json;
mod kept;
mod markdown;
mod one_file;
mod own_layer;
mod plan_clashes;
mod refusals;
mod restore;
mod review;
mod take_original;
mod taking_out;

use std::collections::BTreeMap;

use crate::apply::ApplyRequest;
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{FileChange, ProjectFiles, WritePlan};
use crate::library::tests::apply_at_commit::plan_first_in_any_commit;
use crate::library::tests::memory_store::MemoryStore;
use crate::rendering::ProjectBuiltins;
use crate::unapply::{plan_unapply, UnappliedFile, UnapplyError, UnapplyPlan, UnapplyRequest};

const TEMPLATE: &str = r#"
[[entry]]
fragment = "claude.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "settings.json"
target = ".claude/settings.json"

[[entry]]
fragment = "notes.md"
target = "docs/notes.md"
"#;

/// The user's CLAUDE.md before the apply; executable, so the flag is seen to come back.
const CLAUDE_MD: &str = "# Project\n\nMy notes.\n\nMore notes.\n";
const NOTES_MD: &str = "# Notes\n\nKeep this.\n";
const SETTINGS: &str = "{\"hooks\": {}}\n";

fn library() -> MemoryStore {
    MemoryStore::default()
        .with_template("go", TEMPLATE)
        .with_fragment_bytes("claude.md", b"# Rules\n\nBe brief.\n")
        .with_fragment_bytes("settings.json", SETTINGS.as_bytes())
        .with_fragment_bytes("notes.md", b"# Links\n\nSee the wiki.\n")
}

/// A project with the user's CLAUDE.md and docs/notes.md, after `go` was applied: the apply
/// created .claude/settings.json.
fn applied() -> MemoryProject {
    applied_onto(CLAUDE_MD)
}

/// `applied` with `claude_md` as the user's CLAUDE.md.
fn applied_onto(claude_md: &str) -> MemoryProject {
    applied_from(&library(), claude_md)
}

/// `applied_onto` from `library` instead of `super::library`.
fn applied_from(library: &MemoryStore, claude_md: &str) -> MemoryProject {
    let mut project = MemoryProject::default().with_file("docs/notes.md", NOTES_MD);
    write(&mut project, "CLAUDE.md", claude_md.as_bytes(), true);
    apply(library, project)
}

/// `project` after `go` was applied from `library`.
fn apply(library: &MemoryStore, mut project: MemoryProject) -> MemoryProject {
    let (builtins, values) = (builtins(), BTreeMap::new());
    let request = ApplyRequest {
        template: "go",
        source: "local",
        commit: "c1c1",
        values: &values,
        project: &builtins,
    };
    let plan = plan_first_in_any_commit(library, &project, &request).unwrap();
    project.write_all(plan.write_plan()).unwrap();
    project
}

fn builtins() -> ProjectBuiltins {
    ProjectBuiltins {
        name: "demo".to_string(),
        path: "/work/demo".to_string(),
    }
}

fn write(project: &mut MemoryProject, path: &str, bytes: &[u8], executable: bool) {
    let change = FileChange::write(path, bytes.to_vec(), executable);
    let plan = WritePlan::new(vec![change]).unwrap();
    project.write_all(&plan).unwrap();
}

/// The user's edit: `path` holds what `edit` makes of it, its executable flag unchanged.
fn edit(project: &mut MemoryProject, path: &str, edit: impl Fn(&str) -> String) {
    let edited = edit(&project.text(path).unwrap());
    let executable = project.is_executable(path);
    write(project, path, edited.as_bytes(), executable);
}

fn delete(project: &mut MemoryProject, path: &str) {
    let plan = WritePlan::new(vec![FileChange::remove(path)]).unwrap();
    project.write_all(&plan).unwrap();
}

/// `plan_unapply` in the project `builtins` names.
fn unapplying(
    project: &MemoryProject,
    request: UnapplyRequest,
) -> Result<UnapplyPlan, UnapplyError> {
    plan_unapply(project, request, &builtins())
}

fn plan(project: &MemoryProject) -> UnapplyPlan {
    unapplying(project, UnapplyRequest::Template("go")).unwrap()
}

fn plan_with_error(project: &MemoryProject, request: UnapplyRequest) -> UnapplyError {
    unapplying(project, request).unwrap_err()
}

fn file<'a>(plan: &'a UnapplyPlan, path: &str) -> &'a UnappliedFile {
    let found = plan.files().iter().find(|file| file.path == path);
    found.unwrap_or_else(|| panic!("no planned file {path}"))
}

fn text(bytes: Option<&Vec<u8>>) -> &str {
    std::str::from_utf8(bytes.expect("the file has content")).unwrap()
}

/// The paths under `.ctxm/` after the plan was written.
fn history_paths(project: &MemoryProject) -> Vec<&str> {
    let paths = project.paths().into_iter();
    paths.filter(|path| path.starts_with(".ctxm/")).collect()
}
