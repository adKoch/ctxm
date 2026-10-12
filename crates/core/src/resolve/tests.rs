//! Scenarios of TSK-039: a conflict is marked done only for a file the user names, once the
//! markers ctxm wrote are gone, and only the lock changes.

use super::{find_marker, plan_resolve, Marker, ResolveError};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{
    compose_save, load_history, AppliedFile, AppliedTemplate, BaseCopy, FileChange, History,
    ManagedFile, ProjectError, ProjectFiles, WritePlan, LOCK_PATH,
};
use crate::MergeType;

const MARKED: &str =
    "# Rules\n<<<<<<< ours\nUse make.\n||||||| original\nUse cargo.\n=======\nUse nix.\n>>>>>>> theirs\n";

fn managed(path: &str, conflicted: bool) -> ManagedFile {
    ManagedFile {
        path: path.to_string(),
        template: "rust".to_string(),
        merge_type: MergeType::Replace,
        executable: false,
        has_base: false,
        conflicted,
    }
}

fn history() -> History {
    History {
        templates: vec![AppliedTemplate {
            name: "rust".to_string(),
            source: "local".to_string(),
            commit: "c0ffee1".to_string(),
        }],
        values: Default::default(),
        files: vec![
            managed("a.md", true),
            managed("b.md", true),
            managed("c.md", false),
        ],
    }
}

/// A project an update left with `a.md` and `b.md` conflicted (both marked), `c.md` clean.
fn conflicted_project() -> MemoryProject {
    let applied: Vec<AppliedFile> = ["a.md", "b.md", "c.md"]
        .iter()
        .map(|path| AppliedFile {
            path: path.to_string(),
            merged: MARKED.as_bytes().to_vec(),
            base: BaseCopy::None,
            rendered: b"# Rules\nUse nix.\n".to_vec(),
        })
        .collect();
    let mut project = MemoryProject::default();
    project
        .write_all(&compose_save(&history(), &applied).unwrap())
        .unwrap();
    project
}

fn conflicted_paths(project: &MemoryProject) -> Vec<String> {
    let history = load_history(project).unwrap().unwrap();
    let files = history.files.into_iter().filter(|file| file.conflicted);
    files.map(|file| file.path).collect()
}

#[test]
fn a_fixed_file_is_resolved_by_rewriting_the_lock_alone() {
    let mut project = conflicted_project().with_file("a.md", "# Rules\nUse make and nix.\n");

    let plan = plan_resolve(&project, "a.md").unwrap();

    let paths: Vec<&str> = plan
        .write_plan()
        .changes()
        .iter()
        .map(|c| c.path.as_str())
        .collect();
    assert_eq!(paths, [LOCK_PATH]);
    assert_eq!(plan.conflicts_left(), 1);
    project.write_all(plan.write_plan()).unwrap();
    assert_eq!(conflicted_paths(&project), ["b.md"]);
    assert_eq!(
        project.text("a.md").unwrap(),
        "# Rules\nUse make and nix.\n"
    );
}

#[test]
fn the_last_conflict_resolved_leaves_none() {
    let mut project = conflicted_project()
        .with_file("a.md", "fixed\n")
        .with_file("b.md", "fixed\n");
    project
        .write_all(plan_resolve(&project, "a.md").unwrap().write_plan())
        .unwrap();

    let plan = plan_resolve(&project, "b.md").unwrap();

    assert_eq!(plan.conflicts_left(), 0);
}

#[test]
fn a_file_with_a_marker_left_is_refused_naming_the_line() {
    let project = conflicted_project().with_file("a.md", "fixed\n>>>>>>> theirs\n");

    let error = plan_resolve(&project, "a.md").unwrap_err();

    let marker = Marker {
        line: 2,
        text: ">>>>>>> theirs",
    };
    let expected = ResolveError::MarkersLeft {
        path: "a.md".to_string(),
        marker,
    };
    assert_eq!(error, expected);
    assert!(
        error.to_string().contains("`>>>>>>> theirs` on line 2"),
        "{error}"
    );
}

#[test]
fn a_conflicted_file_that_is_missing_can_be_resolved() {
    let mut project = conflicted_project();
    let removed = WritePlan::new(vec![FileChange::remove("a.md")]).unwrap();
    project.write_all(&removed).unwrap();

    assert!(plan_resolve(&project, "a.md").is_ok());
}

#[test]
fn refusals_name_why() {
    let project = conflicted_project();
    let unmanaged = MemoryProject::default().with_file("a.md", "mine\n");
    let linked = conflicted_project().with_symlink("a.md");

    let cases = [
        (plan_resolve(&unmanaged, "a.md"), ResolveError::NotManaged),
        (
            plan_resolve(&project, "nope.md"),
            ResolveError::NotListed("nope.md".to_string()),
        ),
        (
            plan_resolve(&project, "c.md"),
            ResolveError::NotConflicted("c.md".to_string()),
        ),
        (
            plan_resolve(&linked, "a.md"),
            ResolveError::Unreadable(ProjectError::ThroughSymlink("a.md".to_string())),
        ),
    ];
    for (result, expected) in cases {
        assert_eq!(result.unwrap_err(), expected);
    }
}

#[test]
fn a_path_must_match_the_lock_exactly() {
    let project = conflicted_project();

    let error = plan_resolve(&project, "./a.md").unwrap_err();

    assert_eq!(error, ResolveError::NotListed("./a.md".to_string()));
}

#[test]
fn each_marker_ctxm_writes_is_found_on_its_line() {
    let found = |text: &str| find_marker(text.as_bytes()).map(|marker| (marker.line, marker.text));

    assert_eq!(found(MARKED), Some((2, "<<<<<<< ours")));
    assert_eq!(
        found("a\n||||||| original\n"),
        Some((2, "||||||| original"))
    );
    assert_eq!(
        found("a\r\nb\r\n>>>>>>> theirs\r\n"),
        Some((3, ">>>>>>> theirs"))
    );
    assert_eq!(found("\u{feff}<<<<<<< ours\n"), Some((1, "<<<<<<< ours")));
}

#[test]
fn lines_that_only_look_like_markers_are_not_markers() {
    let clean = [
        "Title\n=======\n",
        "<<<<<<< HEAD\n",
        " <<<<<<< ours\n",
        "<<<<<<< ours \n",
        ">>>>>>> theirs-and-more\n",
        "",
    ];
    for text in clean {
        assert_eq!(find_marker(text.as_bytes()), None, "{text:?}");
    }
}

#[test]
fn markers_are_found_in_bytes_that_are_not_utf8() {
    let bytes = b"\xff\xfe\n<<<<<<< ours\n";

    assert_eq!(find_marker(bytes).map(|marker| marker.line), Some(2));
}
