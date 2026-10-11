//! The canonical path form: one spelling per path, refused rather than normalised.

use super::MemoryStore;
use crate::library::{check_relative, flatten, LibraryError, PathProblem};

fn refused(path: &str) -> PathProblem {
    check_relative(path).expect_err(path)
}

#[test]
fn ordinary_and_dotted_names_are_accepted() {
    for path in [
        "CLAUDE.md",
        "docs/a/b.md",
        ".claude/settings.json",
        ".gitignore",
    ] {
        assert_eq!(check_relative(path), Ok(()), "{path}");
    }
}

#[test]
fn empty_absolute_and_drive_paths_are_refused() {
    assert_eq!(refused(""), PathProblem::Empty);
    assert_eq!(refused("/etc/x"), PathProblem::Absolute);
    assert_eq!(refused("C:/x"), PathProblem::Absolute);
}

#[test]
fn backslashes_are_refused() {
    assert_eq!(refused("a\\b"), PathProblem::Backslash);
    assert_eq!(refused("\\x"), PathProblem::Backslash);
}

#[test]
fn parent_segments_are_refused() {
    assert_eq!(refused(".."), PathProblem::LeavesProject);
    assert_eq!(refused("a/../b"), PathProblem::LeavesProject);
}

#[test]
fn alternative_spellings_are_refused() {
    for path in [".", "./", "./a", "a//b", "a/", "a/./b"] {
        assert_eq!(refused(path), PathProblem::NotCanonical, "{path}");
    }
}

#[test]
fn control_characters_are_refused() {
    assert_eq!(refused("a\nb"), PathProblem::ControlCharacter);
    assert_eq!(refused("a\0b"), PathProblem::ControlCharacter);
}

#[test]
fn invisible_and_separating_characters_are_refused() {
    let rlo = "a\u{202E}dm.exe";
    let zero_width_space = "CLAUDE\u{200B}.md";
    let line_separator = "a\u{2028}b";
    for path in [
        rlo,
        zero_width_space,
        line_separator,
        "a\u{2029}b",
        "a\u{FEFF}",
    ] {
        assert_eq!(refused(path), PathProblem::ControlCharacter, "{path:?}");
    }
}

#[test]
fn ordinary_non_ascii_names_are_accepted() {
    assert_eq!(check_relative("docs/übersicht/日本語.md"), Ok(()));
}

#[test]
fn segments_ending_in_a_dot_or_a_space_are_refused() {
    for path in ["a.", "... ", ".. ", "a/b /c", "..."] {
        assert_eq!(refused(path), PathProblem::TrailingDotOrSpace, "{path}");
    }
}

#[test]
fn the_root_template_name_is_checked_before_the_store_is_asked() {
    let store = MemoryStore::default();

    for name in ["../evil", "/etc/x"] {
        let error = flatten(&store, name).unwrap_err();
        assert!(matches!(error, LibraryError::InvalidName { .. }), "{name}");
    }
}
