//! The git adapter opens the library at a commit only by the commit's own id, and reads a
//! release's commit by the rules every commit is read by (REQ-010; ADR-005; the versions port).

use ctxm_core::library::{open_version, ReleaseStore, TemplateReference};
use ctxm_e2e::apply_sandbox::snapshot_of;
use ctxm_e2e::library_repo::LibraryRepo;
use ctxm_e2e::release_tags::{release, tag_outside_grammar, ReleaseTag};
use ctxm_e2e::released_templates::commit_template;

/// A library whose first commit released `coding` 2.0 and whose head holds later work; returns
/// the first commit too.
fn released_then_edited() -> (LibraryRepo, String) {
    let library = LibraryRepo::init();
    let released = commit_template(&library, "coding", "2.0");
    release(
        &library,
        &ReleaseTag::on(&released, "coding", "2.0").at(100),
    );
    commit_template(&library, "coding", "work after 2.0");
    (library, released)
}

/// The full id the adapter answers for the text, or `None` when the text opens no commit.
fn opened_id(library: &LibraryRepo, text: &str) -> Option<String> {
    let adapter = library.open();
    let opened = adapter.open_commit(text);
    let at_commit = opened.unwrap_or_else(|error| panic!("{text}: {error}"));
    at_commit.map(|at_commit| at_commit.commit)
}

/// The id of the tag object of an annotated tag: an id that is no commit's.
fn annotation_id(library: &LibraryRepo, tag: &str) -> String {
    let tag = library
        .repository()
        .find_reference(&format!("refs/tags/{tag}"));
    tag.expect("the tag").target().expect("an id").to_string()
}

// catches: an abbreviated or upper-case pin that the double opens and the adapter does not,
// or an opened commit whose full id a lock cannot learn.
#[test]
fn a_commit_is_opened_by_its_id_in_any_case_or_an_abbreviation_and_answers_the_full_id() {
    let (library, released) = released_then_edited();

    for written in [
        released.clone(),
        released[..7].to_string(),
        released[..4].to_string(),
        released.to_ascii_uppercase(),
        released[..10].to_ascii_uppercase(),
    ] {
        assert_eq!(opened_id(&library, &written).as_ref(), Some(&released));
    }
}

// catches: a name that can move followed as a commit (a branch, a tag, a release's own tag,
// a revision expression), so what is read at a "commit" changes later; or a tag named like
// an abbreviated id shadowing the commit with that id.
#[test]
fn nothing_but_a_commits_own_id_opens_a_commit() {
    let (library, released) = released_then_edited();
    tag_outside_grammar(&library, &released[..7], &library.head());
    let branch = library.repository().head().expect("a head");
    let annotation = annotation_id(&library, "coding@2.0");

    assert_eq!(opened_id(&library, &released[..7]), Some(released.clone()));
    for moving in [
        branch.shorthand().expect("a branch name"),
        "HEAD",
        "HEAD~1",
        "coding@2.0",
        "refs/tags/coding@2.0",
        "coding@2.0^{}",
        annotation.as_str(),
        &released[..3],
        "0123456789abcdef0123456789abcdef01234567",
        "",
    ] {
        assert_eq!(opened_id(&library, moving), None, "{moving:?}");
    }
}

// catches: a release's commit read by looser rules than the pinned commit, so a symlink
// committed before the release leads out of the library through a version, or is refused for
// another reason than being a symlink, or refused after writing to the library.
#[test]
fn a_symlink_in_a_released_tree_is_refused_as_in_any_commit() {
    let library = LibraryRepo::init();
    commit_template(&library, "coding", "2.0");
    library.symlink("local/fragments/coding/leak.md", "/etc/hostname");
    library.symlink(
        "local/templates/linked/template.toml",
        "../coding/template.toml",
    );
    let released = library.commit_all("symlinks");
    release(
        &library,
        &ReleaseTag::on(&released, "coding", "2.0").at(100),
    );
    library.remove("local/fragments/coding/leak.md");
    library.commit_all("the symlink is gone from the head");

    let before = snapshot_of(library.path());
    let adapter = library.open();
    let release = TemplateReference::parse("coding@2.0").expect("a reference");
    let at_release = open_version(&adapter, &release)
        .expect("read")
        .expect("released");

    let refusals = [
        at_release.read_fragment("coding/leak.md").err(),
        at_release.fragment_exists("coding/leak.md").err(),
        at_release.read_template("linked").err(),
    ];
    for refusal in refusals {
        let message = refusal.expect("refused").to_string();
        assert!(
            message.contains("is a symlink; the library does not follow symlinks"),
            "{message}"
        );
    }
    let listed = at_release.list_templates().expect("listed");
    assert_eq!(listed, ["coding"]);
    assert_eq!(snapshot_of(library.path()), before, "a refused read wrote");
}
