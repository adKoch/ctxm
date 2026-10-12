//! The template adds, drops or keeps files unchanged.

use super::{applied, edit, file, plan, text};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, ProjectFiles};
use crate::library::tests::memory_store::MemoryStore;
use crate::update::UpdateChange;

const ENTRIES_C1: &str = r#"
[[entry]]
fragment = "claude.md"
target = "CLAUDE.md"

[[entry]]
fragment = "old.md"
target = "notes/old.md"

[[entry]]
fragment = "edited.md"
target = "notes/edited.md"

[[entry]]
fragment = "readme.md"
target = "README.md"
merge-type = "markdown-merge"
"#;

const ENTRIES_C2: &str = r#"
[[entry]]
fragment = "claude.md"
target = "CLAUDE.md"

[[entry]]
fragment = "new.md"
target = "notes/new.md"
"#;

const README_BEFORE: &str = "# Readme\n\nMine.\n";

fn fragments() -> MemoryStore {
    MemoryStore::default()
        .with_fragment_bytes("claude.md", b"# Rules\n")
        .with_fragment_bytes("old.md", b"old\n")
        .with_fragment_bytes("edited.md", b"edited\n")
        .with_fragment_bytes("readme.md", b"# Build\n\nRun it.\n")
        .with_fragment_bytes("new.md", b"new\n")
}

/// Applied at C1 with notes/edited.md edited, planned against C2.
fn updated() -> (MemoryProject, crate::update::UpdatePlan) {
    let before = MemoryProject::default().with_file("README.md", README_BEFORE);
    let mut project = applied(&fragments().with_template("go", ENTRIES_C1), before);
    edit(&mut project, "notes/edited.md", "edited by me\n");
    let plan = plan(&fragments().with_template("go", ENTRIES_C2), &project);
    (project, plan)
}

#[test]
fn a_new_target_is_planned_as_in_an_apply() {
    let (_, plan) = updated();

    let new = file(&plan, "notes/new.md");
    assert_eq!(new.change, UpdateChange::Create);
    assert_eq!(text(new.content.as_ref()), "new\n");
    let managed = plan.history().file("notes/new.md").unwrap();
    assert!(!managed.has_base);
}

#[test]
fn a_dropped_file_the_apply_created_and_nobody_edited_is_removed() {
    let (mut project, plan) = updated();

    let old = file(&plan, "notes/old.md");
    assert_eq!(
        (old.change, old.content.as_ref()),
        (UpdateChange::Drop, None)
    );
    project.write_all(plan.write_plan()).unwrap();
    assert_eq!(project.text("notes/old.md"), None);
    assert_eq!(project.text(".ctxm/rendered/notes/old.md"), None);
}

#[test]
fn a_dropped_file_that_existed_before_goes_back_to_its_base() {
    let (mut project, plan) = updated();

    let readme = file(&plan, "README.md");
    assert_eq!(readme.change, UpdateChange::Drop);
    assert_eq!(text(readme.content.as_ref()), README_BEFORE);
    project.write_all(plan.write_plan()).unwrap();
    assert_eq!(project.text("README.md").unwrap(), README_BEFORE);
    assert_eq!(project.text(".ctxm/base/README.md"), None);
}

#[test]
fn a_dropped_file_the_user_edited_is_kept_and_reported() {
    let (mut project, plan) = updated();

    let edited = file(&plan, "notes/edited.md");
    assert_eq!(edited.change, UpdateChange::Keep);
    let kept: Vec<&str> = plan.kept_files().map(|file| file.path.as_str()).collect();
    assert_eq!(kept, vec!["notes/edited.md"]);
    project.write_all(plan.write_plan()).unwrap();
    assert_eq!(project.text("notes/edited.md").unwrap(), "edited by me\n");
}

#[test]
fn dropped_files_are_no_longer_managed_and_unchanged_ones_are_left_alone() {
    let (mut project, plan) = updated();

    assert_eq!(file(&plan, "CLAUDE.md").change, UpdateChange::Unchanged);
    project.write_all(plan.write_plan()).unwrap();
    let history = load_history(&project).unwrap().unwrap();
    let paths: Vec<&str> = history.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, vec!["CLAUDE.md", "notes/new.md"]);
    let written = plan.write_plan().changes().iter();
    assert!(written
        .map(|change| &change.path)
        .all(|path| path != "CLAUDE.md"));
}

#[test]
fn an_edited_dropped_file_that_existed_before_keeps_its_original_and_stays_managed() {
    let before = MemoryProject::default().with_file("README.md", README_BEFORE);
    let mut project = applied(&fragments().with_template("go", ENTRIES_C1), before);
    edit(&mut project, "README.md", "# Readme\n\nMine, edited.\n");
    let plan = plan(&fragments().with_template("go", ENTRIES_C2), &project);

    assert_eq!(file(&plan, "README.md").change, UpdateChange::Keep);
    project.write_all(plan.write_plan()).unwrap();

    assert_eq!(project.text(".ctxm/base/README.md").unwrap(), README_BEFORE);
    let history = load_history(&project).unwrap().unwrap();
    assert!(history.file("README.md").unwrap().has_base);
    assert_eq!(
        project.text("README.md").unwrap(),
        "# Readme\n\nMine, edited.\n"
    );
}

#[test]
fn the_folders_an_update_creates_are_recorded_with_the_applys() {
    let library = fragments().with_template("go", ENTRIES_C1);
    let project = applied(&library, MemoryProject::default());
    let added =
        format!("{ENTRIES_C1}\n[[entry]]\nfragment = \"new.md\"\ntarget = \"tools/a/n.md\"\n");

    let plan = plan(&fragments().with_template("go", &added), &project);

    assert_eq!(plan.history().folders, ["notes", "tools", "tools/a"]);
}
