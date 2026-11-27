//! A template that follows some sources and copies others, stored in a real git library (TSK-069,
//! ADR-017): the followed source's later changes reach it, the copied one's do not, and a clash
//! is refused before anything is written.

use ctxm_core::library::Library;
use ctxm_core::library::{
    compose, ComposeError, ComposeRequest, ComposeSource, Item, LibraryStore, LibraryWriter,
    Manifest,
};
use ctxm_e2e::claude_library::{claude_workflow_library, flatten_ok};
use ctxm_e2e::copy_support::{assert_unchanged, snapshot};
use ctxm_e2e::library_repo::LibraryRepo;

const NOTES: &str = "[variables]\nauthor = \"me\"\n\n[[entry]]\nfragment = \"notes/NOTES.md\"\ntarget = \"NOTES.md\"\n";
const DESCRIPTION: &str = "# Notes and the workflow\n\nFollows `claude-base`,\ncopies *notes*.\n";

fn request(name: &str, sources: &[(&str, bool)], commit: &str) -> ComposeRequest {
    ComposeRequest {
        name: name.to_string(),
        sources: sources
            .iter()
            .map(|(template, follow)| ComposeSource {
                template: template.to_string(),
                follow: *follow,
            })
            .collect(),
        commit: commit.to_string(),
        description: Some(DESCRIPTION.to_string()),
    }
}

/// The workflow library plus a `notes` template; returns it and the commit holding both.
fn library_with_notes() -> (LibraryRepo, String) {
    let (library, _) = claude_workflow_library();
    library.write("local/templates/notes/template.toml", NOTES.as_bytes());
    library.write("local/fragments/notes/NOTES.md", b"first notes\n");
    let commit = library.commit_all("notes");
    (library, commit)
}

/// `mine` follows `claude-base` and copies `notes`; returns the new commit.
fn compose_mine(library: &LibraryRepo, commit: &str) -> String {
    let opened = library.open_at(commit);
    let sources = [("claude-base", true), ("notes", false)];
    let plan = compose(Library::of(&opened), &request("mine", &sources, commit)).expect("composes");
    opened.store_copy(&plan).expect("stores")
}

#[test]
fn the_stored_template_links_the_followed_source_and_owns_the_copied_one_in_one_commit() {
    let (library, commit) = library_with_notes();
    let before = library.commit_count();

    let stored = library.open_at(&compose_mine(&library, &commit));

    assert_eq!(library.commit_count(), before + 1);
    let text = stored.read_template("mine").unwrap().expect("there");
    let manifest = Manifest::parse("mine", &text).expect("valid");
    assert_eq!(manifest.items[0], Item::Link("claude-base".to_string()));
    assert_eq!(manifest.items.len(), 2);
    assert_eq!(manifest.forked_from, [format!("notes@{commit}")]);
    assert_eq!(manifest.description.as_deref(), Some(DESCRIPTION));
    let targets: Vec<_> = flatten_ok(&stored, "mine")
        .entries
        .into_iter()
        .map(|e| e.target)
        .collect();
    assert_eq!(
        targets,
        [
            "CLAUDE.md",
            ".claude/settings.toml",
            ".claude/skills/review",
            "NOTES.md"
        ]
    );
}

#[test]
fn a_change_of_the_followed_source_reaches_the_template_and_one_of_the_copied_source_does_not() {
    let (library, commit) = library_with_notes();
    compose_mine(&library, &commit);
    library.write(
        "local/fragments/claude/CLAUDE.md",
        b"## Testing\n\nCHANGED\n",
    );
    library.write("local/fragments/notes/NOTES.md", b"CHANGED\n");
    let later = library.open_at(&library.commit_all("sources edited"));

    let flattened = flatten_ok(&later, "mine");

    let content = |target: &str| {
        let entry = flattened
            .entries
            .iter()
            .find(|e| e.target == target)
            .expect(target);
        later
            .read_fragment(&entry.fragment)
            .unwrap()
            .expect("readable")
    };
    assert_eq!(content("CLAUDE.md"), b"## Testing\n\nCHANGED\n");
    assert_eq!(content("NOTES.md"), b"first notes\n");
}

#[test]
fn a_clash_between_a_copied_and_a_followed_source_writes_nothing() {
    let (library, commit) = library_with_notes();
    let before = snapshot(&library);
    let opened = library.open_at(&commit);

    let sources = [("rust", false), ("game", true)];
    let error = compose(Library::of(&opened), &request("mine", &sources, &commit)).unwrap_err();

    assert!(matches!(error, ComposeError::EntryClash { .. }), "{error}");
    let message = error.to_string();
    assert!(
        message.contains("`rust`") && message.contains("`game`"),
        "{message}"
    );
    assert_unchanged(&library, &before);
}
