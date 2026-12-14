//! Scenarios of TSK-015: planning an update against two in-memory library commits and a project
//! applied at the first, with local edits.

mod conflicts;
mod directories;
mod dropped_and_added;
mod identity;
mod instance_clashes;
mod listed_once;
mod merging;
mod pin_layers;
mod pin_refusals;
mod pin_support;
mod pins;
mod plan_clashes;
mod plan_clashes_unread;
mod refusals;
mod released_pins;
mod target_rendering;
mod together;
mod up_to_date;

use crate::library::Library;
use std::collections::BTreeMap;

use crate::apply::ApplyRequest;
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{FileChange, ProjectFiles, WritePlan};
use crate::library::tests::apply_at_commit::plan_first_in_any_commit;
use crate::library::tests::memory_store::MemoryStore;
use crate::rendering::ProjectBuiltins;
use crate::update::{plan_update, UpdateError, UpdatePlan, UpdateRequest, UpdatedFile};

const TEMPLATE: &str = r#"
[variables]
lang = "rust"

[[entry]]
fragment = "claude.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "language.md"
target = "docs/language.md"
render = true
"#;

const CLAUDE_MD_C1: &str = "# Rules\n\nBe brief.\n\n# Tools\n\nUse cargo.\n";

/// The library at commit C1.
fn library_c1() -> MemoryStore {
    MemoryStore::default()
        .with_template("go", TEMPLATE)
        .with_fragment_bytes("claude.md", CLAUDE_MD_C1.as_bytes())
        .with_fragment_bytes("language.md", b"Written in {{ lang }}.\n")
}

/// C1 with CLAUDE.md's Tools section changed.
fn library_c2() -> MemoryStore {
    library_c1().with_fragment_bytes("claude.md", tools_changed().as_bytes())
}

fn tools_changed() -> String {
    CLAUDE_MD_C1.replace("Use cargo.", "Use cargo and nix.")
}

fn builtins() -> ProjectBuiltins {
    ProjectBuiltins {
        name: "demo".to_string(),
        path: "/work/demo".to_string(),
    }
}

fn values(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    let owned = pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()));
    owned.collect()
}

/// `project` after `go` was applied from `library` at commit `c1` with `lang = go`.
fn applied(library: &MemoryStore, mut project: MemoryProject) -> MemoryProject {
    let (project_builtins, values) = (builtins(), values(&[("lang", "go")]));
    let request = ApplyRequest {
        template: "go",
        source: "local",
        commit: "c1c1",
        values: &values,
        project: &project_builtins,
    };
    let plan = plan_first_in_any_commit(library, &project, &request).unwrap();
    project.write_all(plan.write_plan()).unwrap();
    project
}

/// A project with `go` applied at C1 and no edits.
fn applied_c1() -> MemoryProject {
    applied(&library_c1(), MemoryProject::default())
}

/// The user's edit: `path` now holds `text`.
fn edit(project: &mut MemoryProject, path: &str, text: &str) {
    let change = FileChange::write(path, text.as_bytes().to_vec(), false);
    project
        .write_all(&WritePlan::new(vec![change]).unwrap())
        .unwrap();
}

fn delete(project: &mut MemoryProject, path: &str) {
    let plan = WritePlan::new(vec![FileChange::remove(path)]).unwrap();
    project.write_all(&plan).unwrap();
}

/// Plans the update of `go` to commit `c2` with `values`.
fn plan_with(
    library: &MemoryStore,
    project: &MemoryProject,
    values: &BTreeMap<String, String>,
) -> Result<UpdatePlan, UpdateError> {
    let project_builtins = builtins();
    let request = UpdateRequest {
        template: "go",
        source: "local",
        commit: "c2c2",
        values,
        project: &project_builtins,
    };
    plan_update(Library::of(library), project, &request)
}

fn plan(library: &MemoryStore, project: &MemoryProject) -> UpdatePlan {
    plan_with(library, project, &BTreeMap::new()).unwrap()
}

fn file<'a>(plan: &'a UpdatePlan, path: &str) -> &'a UpdatedFile {
    let found = plan.files().iter().find(|file| file.path == path);
    found.unwrap_or_else(|| panic!("no planned file {path}"))
}

fn text(bytes: Option<&Vec<u8>>) -> &str {
    std::str::from_utf8(bytes.expect("the file has content")).unwrap()
}
