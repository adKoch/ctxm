//! What planning an edit refuses beyond what a new template refuses (TSK-081, ADR-019 §3).

use super::author_support::{file, kept, request, written};
use super::memory_store::MemoryStore;
use crate::library::Library;
use crate::library::{plan_template_edit, AuthorError};

const OWN: &str = "[[entry]]\nfragment = \"notes/a.md\"\ntarget = \"a.md\"\n";

fn library() -> MemoryStore {
    MemoryStore::default()
        .with_template("notes", OWN)
        .with_fragment_bytes("notes/a.md", b"a")
}

#[test]
fn an_edit_of_a_missing_template_is_refused() {
    let ghost = request("ghost", Vec::new());

    let error = plan_template_edit(Library::of(&MemoryStore::default()), &ghost).unwrap_err();

    assert_eq!(error, AuthorError::UnknownTemplate("ghost".to_string()));
}

#[test]
fn an_edit_cannot_change_a_fragment_another_template_uses() {
    let store = library().with_template("other", OWN);
    let change = request(
        "notes",
        vec![file("a.md", None, written("a.md", "changed"))],
    );

    let error = plan_template_edit(Library::of(&store), &change).unwrap_err();

    let shared = AuthorError::SharedFragment {
        path: "notes/a.md".to_string(),
        template: "other".to_string(),
    };
    assert_eq!(error, shared);
}

#[test]
fn an_edit_cannot_keep_a_fragment_the_template_does_not_use() {
    let store = library().with_fragment_bytes("notes/b.md", b"b");
    let borrowing = request("notes", vec![file("b.md", None, kept("notes/b.md"))]);

    let error = plan_template_edit(Library::of(&store), &borrowing).unwrap_err();

    assert!(matches!(error, AuthorError::NotKept { .. }), "{error}");
}

#[test]
fn an_edit_cannot_write_over_a_file_the_template_does_not_use() {
    let store = library().with_fragment_bytes("notes/stray.md", b"s");
    let over = request("notes", vec![file("s.md", None, written("stray.md", "x"))]);

    let error = plan_template_edit(Library::of(&store), &over).unwrap_err();

    assert_eq!(
        error,
        AuthorError::FragmentExists("notes/stray.md".to_string())
    );
}
