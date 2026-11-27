//! Broken and unsafe templates are refused with an error that names template, entry and reason.

use super::MemoryStore;
use crate::library::Library;
use crate::library::{flatten, EntryProblem, LibraryError, PathProblem};

fn one_entry(fields: &str) -> String {
    format!("[[entry]]\n{fields}\n")
}

fn refusal(fields: &str) -> LibraryError {
    let store = MemoryStore::default()
        .with_template("broken", &one_entry(fields))
        .with_fragment("a.md");
    flatten(Library::of(&store), "broken").unwrap_err()
}

fn problem_of(error: LibraryError) -> EntryProblem {
    match error {
        LibraryError::InvalidEntry {
            template, problem, ..
        } => {
            assert_eq!(template, "broken");
            problem
        }
        other => panic!("expected an invalid entry, got {other}"),
    }
}

#[test]
fn a_link_cycle_is_refused_and_named() {
    let store = MemoryStore::default()
        .with_template("a", &one_entry("link = \"b\""))
        .with_template("b", &one_entry("link = \"a\""));

    let error = flatten(Library::of(&store), "a").unwrap_err();

    let LibraryError::Cycle { path } = &error else {
        panic!("expected a cycle, got {error}")
    };
    assert_eq!(path, &["a", "b", "a"]);
    assert_eq!(error.to_string(), "templates link in a cycle: a -> b -> a");
}

#[test]
fn a_template_linking_itself_is_a_cycle() {
    let store = MemoryStore::default().with_template("a", &one_entry("link = \"a\""));

    assert!(matches!(
        flatten(Library::of(&store), "a"),
        Err(LibraryError::Cycle { .. })
    ));
}

#[test]
fn a_missing_fragment_is_refused() {
    let problem = problem_of(refusal("fragment = \"gone.md\"\ntarget = \"x.md\""));

    assert_eq!(problem, EntryProblem::MissingFragment("gone.md".into()));
}

#[test]
fn an_unknown_merge_type_is_refused() {
    let problem = problem_of(refusal(
        "fragment = \"a.md\"\ntarget = \"x.md\"\nmerge-type = \"smash\"",
    ));

    assert_eq!(problem, EntryProblem::UnknownMergeType("smash".into()));
}

#[test]
fn an_absolute_target_is_refused() {
    let problem = problem_of(refusal("fragment = \"a.md\"\ntarget = \"/etc/passwd\""));

    assert!(matches!(
        problem,
        EntryProblem::UnsafePath {
            problem: PathProblem::Absolute,
            ..
        }
    ));
}

#[test]
fn a_target_leaving_the_project_is_refused() {
    let problem = problem_of(refusal("fragment = \"a.md\"\ntarget = \"docs/../../x.md\""));

    assert!(matches!(
        problem,
        EntryProblem::UnsafePath {
            problem: PathProblem::LeavesProject,
            ..
        }
    ));
}

#[test]
fn an_entry_that_is_neither_link_nor_fragment_is_refused() {
    let problem = problem_of(refusal("target = \"x.md\""));

    assert_eq!(problem, EntryProblem::Incomplete);
}

#[test]
fn the_same_fragment_and_target_twice_in_one_template_is_refused() {
    let twice =
        "fragment = \"a.md\"\ntarget = \"x.md\"\n[[entry]]\nfragment = \"a.md\"\ntarget = \"x.md\"";

    assert_eq!(problem_of(refusal(twice)), EntryProblem::Duplicate);
}

#[test]
fn the_message_names_the_template_the_entry_and_the_reason() {
    let message = refusal("fragment = \"gone.md\"\ntarget = \"x.md\"").to_string();

    assert_eq!(
        message,
        "template `broken`, entry 1 (fragment `gone.md`): the library has no fragment `gone.md`"
    );
}

#[test]
fn a_broken_linked_template_refuses_the_whole_flatten() {
    let store = MemoryStore::default()
        .with_template("outer", &one_entry("link = \"inner\""))
        .with_template(
            "inner",
            &one_entry("fragment = \"gone.md\"\ntarget = \"x.md\""),
        );

    let error = flatten(Library::of(&store), "outer").unwrap_err();

    assert!(error.to_string().starts_with("template `inner`, entry 1"));
}

#[test]
fn a_link_with_any_other_key_is_refused_as_such() {
    for extra in ["render = true", "render = false", "target = \"x.md\""] {
        let problem = problem_of(refusal(&format!("link = \"other\"\n{extra}")));

        assert_eq!(problem, EntryProblem::LinkWithSettings, "{extra}");
    }
}

#[test]
fn a_path_with_a_newline_is_refused_and_printed_escaped() {
    let error = refusal("fragment = \"a.md\"\ntarget = \"x\\ny\"");

    assert!(error.to_string().contains("x\\ny"));
    assert_eq!(error.to_string().lines().count(), 1);
}

#[test]
fn a_link_to_a_missing_template_names_who_linked_it() {
    let store = MemoryStore::default().with_template("outer", &one_entry("link = \"nowhere\""));

    let error = flatten(Library::of(&store), "outer").unwrap_err();

    assert_eq!(
        error.to_string(),
        "template `outer` links `nowhere`, which does not exist"
    );
}
