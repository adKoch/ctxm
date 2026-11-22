//! Releases in a `LibraryRepo` (REQ-010): the git tag `<template>@<version>` on a chosen commit at
//! a chosen release time, and the hostile tags a reader of releases must survive. Each case is one
//! call on a commit that exists; `released_templates` also writes what is released.
//!
//! The grammar is the core's. An honest call panics on a name outside it and a hostile one on a
//! name inside it, so a case never turns into the other kind unnoticed.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use ctxm_core::library::{TemplateReference, Version};
use git2::{Commit, Object, Oid, Signature, Time};

use crate::library_repo::LibraryRepo;

const MESSAGE: &str = "release";

/// The time of a tag outside the grammar: it is no release, so nothing should come to read it.
const NO_RELEASE_TIME: i64 = 0;

/// One release to tag.
pub struct ReleaseTag<'a> {
    pub template: &'a str,
    pub version: &'a str,
    /// The full id of the commit the release marks.
    pub commit: &'a str,
    /// Seconds since the Unix epoch, kept as the tag's own time: a greater one is a newer release.
    pub released_at: i64,
}

impl ReleaseTag<'_> {
    /// The tag's name as the core writes it; panics when the core refuses the name or the version.
    pub fn name(&self) -> String {
        let version = Version::parse(self.version).expect("a version inside the grammar");
        let reference = TemplateReference::at(self.template, version).expect("a template name");
        reference.to_string()
    }
}

/// Tags the commit as the release: an annotated tag carrying the release time. Panics when the
/// release exists.
pub fn release(library: &LibraryRepo, tag: &ReleaseTag) {
    let commit = commit_of(library, tag.commit).into_object();
    add_tag(library, tag, &commit);
}

/// Replaces the release's tag by one on `moved.commit`, as `git tag -f` does: a released version
/// that changed. Panics unless the release exists on another commit.
pub fn move_release(library: &LibraryRepo, moved: &ReleaseTag) {
    let name = moved.name();
    let commit = commit_of(library, moved.commit).into_object();
    assert_ne!(
        released_commit(library, &name),
        commit.id(),
        "{name} must move"
    );
    library
        .repository()
        .tag(&name, &commit, &tagger(moved.released_at), MESSAGE, true)
        .expect("the tag moves");
}

/// Tags the tree of `tag.commit` instead of the commit: a release that names no commit.
pub fn release_on_tree(library: &LibraryRepo, tag: &ReleaseTag) {
    let tree = commit_of(library, tag.commit).tree().expect("a tree");
    add_tag(library, tag, tree.as_object());
}

/// Tags the template's `template.toml` as it is in `tag.commit`, instead of the commit.
pub fn release_on_blob(library: &LibraryRepo, tag: &ReleaseTag) {
    let manifest = format!("local/templates/{}/template.toml", tag.template);
    let tree = commit_of(library, tag.commit).tree().expect("a tree");
    let entry = tree.get_path(Path::new(&manifest));
    let entry = entry.expect("the template in the commit");
    let blob = entry.to_object(library.repository()).expect("a blob");
    add_tag(library, tag, &blob);
}

/// Writes an annotated tag named `name`, which is no `<template>@<version>`, on the commit:
/// `coding@2`, `coding@v2.0`, `coding@../x`, `coding@2.0^{}`.
///
/// The tag is a line of `packed-refs`, never made through git: git refuses to create half of
/// these names, yet a reader meets them in a library it did not write. Listing references by
/// glob shows every tag. Beside one name git refuses, `tag_names` comes back empty and
/// `tag_foreach` stops at it, both without an error: the honest releases are hidden too.
pub fn tag_outside_grammar(library: &LibraryRepo, name: &str, commit: &str) {
    assert!(
        is_outside_grammar(name),
        "{name} is a release: use `release`"
    );
    assert!(fits_one_line(name), "{name:?} would break packed-refs");
    let commit = commit_of(library, commit).into_object();
    let repository = library.repository();
    let tagger = tagger(NO_RELEASE_TIME);
    let tag = repository.tag_annotation_create(name, &commit, &tagger, MESSAGE);
    append_packed_tag(library, name, tag.expect("a tag object"));
    assert!(
        lists_tag(library, name),
        "{name} is not listed: no case was built"
    );
}

fn commit_of<'a>(library: &'a LibraryRepo, id: &str) -> Commit<'a> {
    let id = Oid::from_str(id).expect("a commit id");
    library.repository().find_commit(id).expect("a commit")
}

fn add_tag(library: &LibraryRepo, tag: &ReleaseTag, target: &Object) {
    let tagger = tagger(tag.released_at);
    let added = library
        .repository()
        .tag(&tag.name(), target, &tagger, MESSAGE, false);
    added.expect("a new tag");
}

fn tagger(released_at: i64) -> Signature<'static> {
    let when = Time::new(released_at, 0);
    Signature::new("Library Owner", "owner@example.test", &when).expect("signature")
}

fn released_commit(library: &LibraryRepo, name: &str) -> Oid {
    let tag = library.repository().find_reference(&tag_reference(name));
    let commit = tag.expect("a release to move").peel_to_commit();
    commit.expect("a release on a commit").id()
}

fn is_outside_grammar(name: &str) -> bool {
    TemplateReference::parse(name).map_or(true, |reference| reference.version().is_none())
}

/// A control character would end the line or the reading of the file, losing every later tag.
fn fits_one_line(name: &str) -> bool {
    !name.chars().any(char::is_control)
}

fn append_packed_tag(library: &LibraryRepo, name: &str, tag: Oid) {
    let packed = library.repository().path().join("packed-refs");
    let mut options = OpenOptions::new();
    let lines = options.create(true).append(true).open(packed);
    let mut lines = lines.expect("packed-refs opens");
    writeln!(lines, "{tag} {}", tag_reference(name)).expect("a line written");
}

fn lists_tag(library: &LibraryRepo, name: &str) -> bool {
    let tags = library.repository().references_glob("refs/tags/*");
    let wanted = tag_reference(name);
    tags.expect("tags listed")
        .flatten()
        .any(|tag| tag.name() == Some(wanted.as_str()))
}

fn tag_reference(name: &str) -> String {
    format!("refs/tags/{name}")
}
