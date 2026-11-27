//! What planning an authored template refuses, each with its reason (TSK-081, REQ-004 §4).

use crate::library::Library;
use std::collections::BTreeMap;

use super::author_support::{executable, file, kept, request, written};
use super::memory_store::MemoryStore;
use crate::library::{
    plan_new_template, AuthorError, AuthorRequest, EntryProblem, LibraryError, PathProblem,
};

fn one_file(name: &str, target: &str, merge_type: Option<&str>) -> AuthorRequest {
    request(name, vec![file(target, merge_type, written("a.md", "a"))])
}

fn refusal(request: &AuthorRequest) -> AuthorError {
    plan_new_template(Library::of(&MemoryStore::from_fixtures()), request).unwrap_err()
}

fn path_problem(error: &AuthorError) -> Option<PathProblem> {
    match error {
        AuthorError::Library(LibraryError::InvalidName { problem, .. }) => Some(*problem),
        AuthorError::Library(LibraryError::InvalidEntry {
            problem: EntryProblem::UnsafePath { problem, .. },
            ..
        }) => Some(*problem),
        _ => None,
    }
}

#[test]
fn a_taken_name_is_refused() {
    let error = refusal(&one_file("rust", "a.md", None));

    assert_eq!(error, AuthorError::TemplateExists("rust".to_string()));
}

#[test]
fn malformed_names_are_refused() {
    let names = [
        ("", PathProblem::Empty),
        ("a/../b", PathProblem::LeavesProject),
        ("/abs", PathProblem::Absolute),
        (".git", PathProblem::GitFolder),
        ("a/.GIT", PathProblem::GitFolder),
        ("a\nb", PathProblem::ControlCharacter),
        ("a\u{202E}b", PathProblem::ControlCharacter),
        ("a\\b", PathProblem::Backslash),
    ];
    for (name, problem) in names {
        let error = refusal(&one_file(name, "a.md", None));
        assert_eq!(path_problem(&error), Some(problem), "{name:?}");
        assert_eq!(error.to_string().lines().count(), 1, "{name:?}");
    }
}

#[test]
fn targets_inside_git_or_outside_the_project_are_refused() {
    let targets = [
        (".git/hooks/pre-commit", PathProblem::GitFolder),
        ("sub/.Git/config", PathProblem::GitFolder),
        ("../outside", PathProblem::LeavesProject),
        ("/etc/passwd", PathProblem::Absolute),
        ("C:x", PathProblem::Absolute),
        ("a/./b", PathProblem::NotCanonical),
        ("a.. ", PathProblem::TrailingDotOrSpace),
    ];
    for (target, problem) in targets {
        let error = refusal(&one_file("notes", target, None));
        assert_eq!(path_problem(&error), Some(problem), "{target:?}");
        assert!(error.to_string().contains("target"), "{error}");
    }
}

#[test]
fn a_written_fragment_path_leaving_the_own_folder_is_refused() {
    let leaving = request(
        "notes",
        vec![file("a.md", None, written("../rust/x.md", "x"))],
    );

    assert_eq!(
        path_problem(&refusal(&leaving)),
        Some(PathProblem::LeavesProject)
    );
}

#[test]
fn an_unknown_merge_type_is_refused() {
    let error = refusal(&one_file("notes", "a.md", Some("merge-it")));

    assert!(
        error.to_string().contains("unknown merge type `merge-it`"),
        "{error}"
    );
}

#[test]
fn the_same_target_and_fragment_twice_is_refused() {
    let twice = request(
        "notes",
        vec![
            file("a.md", None, written("a.md", "a")),
            file("a.md", Some("append"), written("a.md", "a")),
        ],
    );

    assert!(refusal(&twice).to_string().contains("listed twice"));
}

#[test]
fn two_contents_for_one_fragment_are_refused() {
    let two = request(
        "notes",
        vec![
            file("a.md", None, written("x.md", "one")),
            file("b.md", None, written("x.md", "two")),
        ],
    );

    assert_eq!(
        refusal(&two),
        AuthorError::ConflictingFragment("notes/x.md".to_string())
    );
}

#[test]
fn a_fragment_inside_another_written_one_is_refused() {
    let nested = request(
        "notes",
        vec![
            file("a.md", None, written("x", "file")),
            file("b.md", None, written("x/y.md", "inside")),
        ],
    );

    assert!(matches!(
        refusal(&nested),
        AuthorError::OverlappingFragments { .. }
    ));
}

#[test]
fn invalid_variable_names_are_refused() {
    for name in ["project", "1x", "a-b", "true", ""] {
        let mut bad = one_file("notes", "a.md", None);
        bad.variables = BTreeMap::from([(name.to_string(), "v".to_string())]);
        let error = refusal(&bad);
        assert!(matches!(
            error,
            AuthorError::Library(LibraryError::InvalidVariable { .. })
        ));
    }
}

#[test]
fn a_new_template_cannot_write_over_a_fragment_of_another() {
    let over = request(
        "claude",
        vec![file("CLAUDE.md", None, written("CLAUDE.md", "x"))],
    );

    assert_eq!(
        refusal(&over),
        AuthorError::FragmentExists("claude/CLAUDE.md".to_string())
    );
}

#[test]
fn a_new_template_cannot_keep_a_fragment() {
    let borrowing = request("notes", vec![file("a.md", None, kept("claude/CLAUDE.md"))]);

    assert!(matches!(refusal(&borrowing), AuthorError::NotKept { .. }));
}

#[test]
fn a_new_file_inside_a_directory_fragment_of_another_template_is_refused() {
    let hooks = "[[entry]]\nfragment = \"claude/hooks\"\ntarget = \".claude/hooks\"\n";
    let store = MemoryStore::default()
        .with_template("other", hooks)
        .with_directory("claude/hooks")
        .with_fragment_bytes("claude/hooks/a.sh", b"#!/bin/sh\n");
    let hook = request(
        "claude",
        vec![file("x.sh", None, executable("hooks/x.sh", "x"))],
    );

    let error = plan_new_template(Library::of(&store), &hook).unwrap_err();

    let shared = AuthorError::SharedFragment {
        path: "claude/hooks/x.sh".to_string(),
        template: "other".to_string(),
    };
    assert_eq!(error, shared);
}
