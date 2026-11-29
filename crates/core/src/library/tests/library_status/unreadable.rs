//! A template the status cannot read is listed, and the others still come (the owner's answer
//! to Q-O18, "List and go on"); a store that cannot be read still ends the status.

use super::{content, library_after_edit, warnings, MemoryLibrary, FRAGMENT_ENTRY};
use crate::library::{library_warnings, Library, LibraryError, LibraryWarning, ReleaseStore};

fn names_and_words(warned: &[LibraryWarning]) -> Vec<(&str, &'static str)> {
    let pair = |warning| (template_of(warning), LibraryWarning::name(warning));
    warned.iter().map(pair).collect()
}

fn template_of(warning: &LibraryWarning) -> &str {
    match warning {
        LibraryWarning::Unreleased { template }
        | LibraryWarning::Unversioned { template, .. }
        | LibraryWarning::LinksOlder { template, .. }
        | LibraryWarning::Unreadable { template, .. } => template,
    }
}

const INVALID_TOML: &str = "[[entry]\nlink = \"coding\"\n";

const THE_OTHERS: [(&str, &str); 2] = [("coding", "unversioned"), ("python", "links-older")];

// catches: an unreleased draft whose `template.toml` is not TOML ending the whole status, or
// left out of it.
#[test]
fn an_unreleased_draft_with_invalid_toml_is_listed_and_the_others_still_come() {
    let library = library_after_edit()
        .with_commit(content(b"Rule edited.\n").with_template("draft", INVALID_TOML));

    let warned = warnings(&library);

    let [coding, python] = THE_OTHERS;
    assert_eq!(
        names_and_words(&warned),
        [coding, ("draft", "unreadable"), python]
    );
    assert!(!warned[1].to_string().contains('\n'), "{}", warned[1]);
}

// catches: a template linking a refused name ending the whole status, or left out of it.
#[test]
fn a_template_with_a_refused_link_name_is_listed_and_the_others_still_come() {
    let library = library_after_edit().with_commit(
        content(b"Rule edited.\n").with_template("app", "[[entry]]\nlink = \"../coding\"\n"),
    );

    let warned = warnings(&library);

    let [coding, python] = THE_OTHERS;
    assert_eq!(
        names_and_words(&warned),
        [("app", "unreadable"), coding, python]
    );
}

// catches: a store that cannot be read listed as an unreadable template instead of ending the
// status.
#[test]
fn a_release_whose_commit_is_lost_still_ends_the_status() {
    let library = MemoryLibrary::new(content(b"Rule.\n")).with_lost_release("coding", "1.0");
    let now = library
        .open_commit(&library.commit())
        .unwrap()
        .expect("the head");
    let handle = Library {
        store: now.library.as_ref(),
        releases: &library,
    };

    let ended = library_warnings(handle);

    assert!(matches!(ended, Err(LibraryError::Store(_))), "{ended:?}");
}

fn of_draft(library: &MemoryLibrary) -> Vec<LibraryWarning> {
    let all = warnings(library);
    all.into_iter()
        .filter(|warning| template_of(warning) == "draft")
        .collect()
}

fn released_with(text: &str) -> MemoryLibrary {
    let broken = content(b"Rule.\n").with_template("draft", text);
    MemoryLibrary::new(broken).with_release("draft", "1.0", 100)
}

// catches: a template whose `[variables]` a fragment could not reach ending the status, or
// left out of it.
#[test]
fn a_template_with_a_reserved_variable_name_is_listed_as_unreadable() {
    let library = released_with("[variables]\nproject = \"x\"\n");

    let warned = of_draft(&library);

    assert_eq!(names_and_words(&warned), [("draft", "unreadable")]);
    assert!(matches!(
        &warned[0],
        LibraryWarning::Unreadable {
            error: LibraryError::InvalidVariable { .. },
            ..
        }
    ));
}

// catches: a released template whose `template.toml` is invalid now ending the status, or left
// out of it.
#[test]
fn a_released_template_with_invalid_toml_now_is_listed_as_unreadable() {
    let library = released_with(INVALID_TOML);

    let warned = of_draft(&library);

    assert_eq!(names_and_words(&warned), [("draft", "unreadable")]);
}

// catches: a latest release whose `template.toml` is invalid, under a valid one now, ending the
// status, or left out of it.
#[test]
fn a_latest_release_with_invalid_toml_under_a_valid_one_now_is_listed_and_the_status_goes_on() {
    let draft = |text: &str| content(b"Rule.\n").with_template("draft", text);
    let library = MemoryLibrary::new(draft(INVALID_TOML))
        .with_release("draft", "1.0", 100)
        .with_commit(draft(FRAGMENT_ENTRY));

    let warned = warnings(&library);

    let expected = [
        ("coding", "unreleased"),
        ("draft", "unreadable"),
        ("python", "unreleased"),
    ];
    assert_eq!(names_and_words(&warned), expected);
}

// catches: the line naming the template twice, a written `\n` read as a line break, or a line
// break left in the line.
#[test]
fn the_unreadable_line_names_the_template_once_and_keeps_a_written_backslash_apart() {
    let library = released_with("[variables]\n\"a\\\\nb\" = \"x\"\n");

    let line = of_draft(&library)[0].to_string();

    assert_eq!(line.matches("draft").count(), 1, "{line}");
    assert!(!line.contains('\n') && line.contains("a\\\\nb"), "{line}");
}

// catches: the core's own words escaped with the outside text, so the backslash sentence prints
// "`\\`" in the line while every other refusal prints "`\`".
#[test]
fn the_unreadable_line_escapes_the_name_and_keeps_the_cores_own_words() {
    let library = released_with("[[entry]]\nlink = \"a\\\\b\"\n");

    let line = of_draft(&library)[0].to_string();

    assert!(line.contains("`a\\\\b`"), "{line}");
    assert!(line.contains("uses `\\`; the separator"), "{line}");
}
