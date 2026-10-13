//! Join by copy composes nothing when it cannot be done properly (TSK-022).

use super::copying::request;
use super::memory_store::MemoryStore;
use crate::library::{compose_copy, escaped, CopyError, LibraryError};

fn refusal(store: &MemoryStore, name: &str, sources: &[&str]) -> String {
    compose_copy(store, &request(name, sources))
        .unwrap_err()
        .to_string()
}

#[test]
fn a_name_that_is_taken_or_not_canonical_is_refused() {
    let store = MemoryStore::from_fixtures();

    assert!(refusal(&store, "rust", &["game"]).contains("already exists"));
    for name in ["../x", "x/", "a//b", "", "/abs", "a\\b"] {
        assert!(
            refusal(&store, name, &["game"]).contains("is refused"),
            "{name:?}"
        );
    }
}

#[test]
fn a_name_with_a_git_segment_is_an_invalid_name_naming_it() {
    let store = MemoryStore::from_fixtures();

    for name in [".git", "a/.git", ".git/b", "a/.GIT/b"] {
        let error = compose_copy(&store, &request(name, &["rust"])).unwrap_err();
        assert!(
            matches!(error, CopyError::Library(LibraryError::InvalidName { .. })),
            "{name:?}: {error}"
        );
        assert!(error.to_string().contains("`.git`"), "{error}");
    }
}

#[test]
fn a_missing_or_listed_twice_source_is_refused() {
    let store = MemoryStore::from_fixtures();

    assert!(refusal(&store, "new", &["missing"]).contains("does not exist"));
    assert!(refusal(&store, "new", &["rust", "rust"]).contains("listed twice"));
    assert!(refusal(&store, "new", &[]).contains("at least one"));
}

#[test]
fn a_broken_source_is_an_error_naming_it() {
    let store = MemoryStore::from_fixtures().with_template("broken", "[[entry]]\nlink = \"nope\"");

    let error = compose_copy(&store, &request("new", &["broken"])).unwrap_err();

    assert!(matches!(
        error,
        CopyError::Library(LibraryError::UnknownTemplate { .. })
    ));
}

#[test]
fn copied_fragments_never_land_on_a_path_the_library_uses() {
    let store = MemoryStore::from_fixtures()
        .with_fragment_bytes("taken", b"a file where a folder is needed")
        .with_fragment_bytes("mine/rust/rustfmt.toml", b"already here");

    assert!(refusal(&store, "taken", &["rust"]).contains("already uses the fragment path `taken`"));
    assert!(refusal(&store, "mine", &["rust"]).contains("mine/rust/rustfmt.toml"));
}

#[test]
fn a_listed_file_that_cannot_be_read_is_named_as_the_preview_prints_it() {
    let hostile = "dir/it's \"a\"\x1b[31m\u{202E}.md";
    let store = MemoryStore::default()
        .with_template("a", "[[entry]]\nfragment = \"dir\"\ntarget = \"dir\"\n")
        .with_directory("dir")
        .with_fragment_bytes(hostile, b"x")
        .with_unreadable(hostile);

    let message = refusal(&store, "new", &["a"]);

    assert!(message.contains(&format!("\"{}\" was listed", escaped(hostile))));
}
