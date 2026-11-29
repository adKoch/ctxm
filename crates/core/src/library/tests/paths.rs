//! The canonical path form: one spelling per path, refused rather than normalised.

use super::memory_store::MemoryStore;
use crate::library::{
    check_relative, check_storable, escaped, escaped_within, flatten, Library, LibraryError,
    PathProblem,
};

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
fn a_stored_name_refuses_a_git_segment_that_a_target_may_have() {
    for path in [".git", "a/.git", ".git/hooks/x", "a/.Git/b"] {
        assert_eq!(check_relative(path), Ok(()), "{path}");
        assert_eq!(check_storable(path), Err(PathProblem::GitFolder), "{path}");
    }
    for path in [".gitignore", "a.git", "git", ".github/x"] {
        assert_eq!(check_storable(path), Ok(()), "{path}");
    }
    assert_eq!(check_storable("a/../b"), Err(PathProblem::LeavesProject));
}

#[test]
fn the_root_template_name_is_checked_before_the_store_is_asked() {
    let store = MemoryStore::default();

    for name in ["../evil", "/etc/x"] {
        let error = flatten(Library::of(&store), name).unwrap_err();
        assert!(matches!(error, LibraryError::InvalidName { .. }), "{name}");
    }
}

#[test]
fn escaping_leaves_plain_text_and_apostrophes_alone() {
    assert_eq!(escaped("claude-base/ünï it's"), "claude-base/ünï it's");
}

#[test]
fn escaping_writes_out_controls_line_breaks_quotes_and_backslashes() {
    assert_eq!(escaped("a\u{1b}[31m\nb\tc"), "a\\u{1b}[31m\\nb\\tc");
    assert_eq!(escaped("a\"b\\c"), "a\\\"b\\\\c");
}

#[test]
fn the_preview_and_render_errors_escape_with_the_same_function() {
    use crate::library::Flattened;
    use crate::rendering::{RenderError, RenderProblem};
    let hostile = "it's \"q\" \\ \u{1b} \u{200b}";
    let flattened = Flattened {
        template: "t".to_string(),
        entries: vec![],
        variables: [("lang".to_string(), hostile.to_string())].into(),
    };
    let error = RenderError {
        fragment: hostile.to_string(),
        problem: RenderProblem::NotUtf8,
    };

    let line = format!("variable lang = \"{}\"\n", escaped(hostile));
    assert!(flattened.preview().ends_with(&line));
    assert!(error.to_string().contains(&escaped(hostile)));
}

#[test]
fn escaping_writes_out_invisible_characters() {
    for hidden in ['\u{202e}', '\u{200b}', '\u{feff}', '\u{2028}'] {
        let expected = format!("a\\u{{{:x}}}b", u32::from(hidden));
        assert_eq!(escaped(&format!("a{hidden}b")), expected);
    }
}

// catches: a cut that counts characters before escaping, so a name of escapes prints several
// times the length a one-line message promises.
#[test]
fn a_cut_counts_the_escapes_it_prints_and_keeps_each_whole() {
    let hostile = "\u{202e}".repeat(10);

    let shown = escaped_within(&hostile, 20);

    assert_eq!(shown, format!("{}...", "\\u{202e}".repeat(2)));
}

// catches: a raw name cut by its characters while the escaped one is cut by what it prints, so
// a porcelain field, escaped by its adapter, runs several times the length of the line.
#[test]
fn a_raw_name_is_cut_at_the_same_character_as_the_escaped_one() {
    let error = LibraryError::InvalidName {
        name: "\u{202e}".repeat(300),
        version: None,
        problem: PathProblem::ControlCharacter,
    };

    assert_eq!(escaped(&error.raw_message()), error.to_string());
}
