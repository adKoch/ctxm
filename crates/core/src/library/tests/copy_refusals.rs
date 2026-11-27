//! Join by copy composes nothing when it cannot be done properly (TSK-022), nor does a template
//! whose copied and followed sources clash (TSK-069, ADR-017).

use super::copy_modes::mixed;
use super::copying::request;
use super::memory_store::MemoryStore;
use crate::library::Library;
use crate::library::{compose, compose_copy, escaped, ComposeError, CopyError, LibraryError};

fn refusal(store: &MemoryStore, name: &str, sources: &[&str]) -> String {
    compose_copy(Library::of(store), &request(name, sources))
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
        let error = compose_copy(Library::of(&store), &request(name, &["rust"])).unwrap_err();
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

    let error = compose_copy(Library::of(&store), &request("new", &["broken"])).unwrap_err();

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

#[test]
fn a_copied_and_a_followed_source_with_the_same_fragment_and_target_clash() {
    let store = MemoryStore::from_fixtures();

    let error = compose(
        Library::of(&store),
        &mixed("t", &[("claude-base", false), ("rust", true)]),
    );

    let clash = ComposeError::EntryClash {
        fragment: "claude/CLAUDE.md".to_string(),
        target: "CLAUDE.md".to_string(),
        copied: "claude-base".to_string(),
        followed: "rust".to_string(),
    };
    assert_eq!(error, Err(clash.clone()));
    let message = clash.to_string();
    for named in [
        "`claude-base`",
        "`rust`",
        "`claude/CLAUDE.md`",
        "`CLAUDE.md`",
    ] {
        assert!(message.contains(named), "{message}");
    }
}

#[test]
fn a_copied_and_a_followed_source_setting_the_same_variable_clash() {
    let store = MemoryStore::default()
        .with_template("x", "[variables]\nlang = \"rust\"\n")
        .with_template("y", "[variables]\nlang = \"go\"\nother = \"1\"\n");

    let error = compose(
        Library::of(&store),
        &mixed("t", &[("y", true), ("x", false)]),
    )
    .unwrap_err();

    let clash = ComposeError::VariableClash {
        variable: "lang".to_string(),
        copied: "x".to_string(),
        followed: "y".to_string(),
    };
    assert_eq!(error, clash);
    assert_eq!(
        error.to_string(),
        "copied source `x` and followed source `y` both set the variable `lang`"
    );
}

#[test]
fn a_mixed_template_is_refused_as_a_copy_is() {
    let store = MemoryStore::from_fixtures();

    let taken = compose(Library::of(&store), &mixed("rust", &[("game", true)])).unwrap_err();
    let missing = compose(
        Library::of(&store),
        &mixed("t", &[("rust", false), ("nope", true)]),
    )
    .unwrap_err();

    assert_eq!(
        taken,
        ComposeError::Refused(CopyError::TemplateExists("rust".to_string()))
    );
    assert!(missing.to_string().contains("does not exist"), "{missing}");
}
