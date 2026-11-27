//! A template the status cannot read is listed, and the others still come (the owner's answer
//! to Q-O18, "List and go on"); a store that cannot be read still ends the status.

use super::{content, library_after_edit, warnings, MemoryLibrary};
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

const THE_OTHERS: [(&str, &str); 2] = [("coding", "unversioned"), ("python", "links-older")];

// catches: an unreleased draft whose `template.toml` is not TOML ending the whole status, or
// left out of it.
#[test]
fn an_unreleased_draft_with_invalid_toml_is_listed_and_the_others_still_come() {
    let library = library_after_edit().with_commit(
        content(b"Rule edited.\n").with_template("draft", "[[entry]\nlink = \"coding\"\n"),
    );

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
