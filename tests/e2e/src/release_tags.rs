//! Releases in a `LibraryRepo` (REQ-010): the git tag `<template>@<version>` on a chosen commit at
//! a chosen release time, and the hostile tags a reader of releases must survive. Each case is one
//! call on a commit that exists; `released_templates` also writes what is released.
//!
//! The grammar is the core's. A call given a `ReleaseTag` panics on a name outside the grammar,
//! wherever it puts the tag; `tag_outside_grammar` panics on a name inside it. So a release never
//! turns into a tag that is none, or the other way, unnoticed.

mod packed;
mod targets;

use ctxm_core::library::{TemplateReference, Version};
use git2::{Commit, Object, Oid, Signature, Time};

use crate::library_repo::LibraryRepo;

pub use targets::{
    release_following_branch, release_on_blob, release_on_tree, release_without_tagger,
};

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
    /// `None` is a tag made by hand without a time (`git tag <name> <commit>`): no tag object.
    pub released_at: Option<i64>,
}

impl<'a> ReleaseTag<'a> {
    /// The release of the commit as a tag made by hand without a time; `at` gives it one.
    pub fn on(commit: &'a str, template: &'a str, version: &'a str) -> Self {
        Self {
            template,
            version,
            commit,
            released_at: None,
        }
    }

    /// The same release tagged at that second.
    pub fn at(self, released_at: i64) -> Self {
        Self {
            released_at: Some(released_at),
            ..self
        }
    }

    /// The tag's name as the core writes it; panics when the core refuses the name or the version.
    pub fn name(&self) -> String {
        let version = Version::parse(self.version).expect("a version inside the grammar");
        let reference = TemplateReference::at(self.template, version).expect("a template name");
        reference.to_string()
    }
}

/// Tags the commit as the release. Panics when the release exists.
pub fn release(library: &LibraryRepo, tag: &ReleaseTag) {
    add_tag(library, tag, commit_of(library, tag.commit).as_object());
}

/// Puts the release's tag on `moved.commit`, as `git tag -f` leaves it: a released version that
/// changed. Panics unless the release exists on another commit.
pub fn move_release(library: &LibraryRepo, moved: &ReleaseTag) {
    let name = moved.name();
    let commit = commit_of(library, moved.commit);
    assert_ne!(
        released_commit(library, &name),
        commit.id(),
        "{name} must move"
    );
    library
        .repository()
        .tag_delete(&name)
        .expect("the tag leaves its commit");
    add_tag(library, moved, commit.as_object());
}

/// Keeps the release as a line of `packed-refs`, where `git pack-refs` (and so `git gc`) moves
/// tags. It is also the only way a library holds a tag beside a tag below its name
/// (`coding@2.0` and `coding@2.0/extra@1.0`): as files, one would be a folder.
pub fn release_packed(library: &LibraryRepo, tag: &ReleaseTag) {
    let commit = commit_of(library, tag.commit);
    let name = tag.name();
    let target = match tag.released_at {
        Some(time) => annotate(library, &commit, &Annotation { name: &name, time }),
        None => commit.id(),
    };
    packed::pack_tag(library, &tag_reference(&name), target);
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
    let commit = commit_of(library, commit);
    let outside = Annotation {
        name,
        time: NO_RELEASE_TIME,
    };
    let target = annotate(library, &commit, &outside);
    packed::pack_tag(library, &tag_reference(name), target);
    assert!(
        lists_tag(library, name),
        "{name} is not listed: no case was built"
    );
}

/// Where the library keeps a template's `template.toml`, as a repository path.
pub fn manifest_path(template: &str) -> String {
    format!("local/templates/{template}/template.toml")
}

fn commit_of<'a>(library: &'a LibraryRepo, id: &str) -> Commit<'a> {
    let id = Oid::from_str(id).expect("a commit id");
    library.repository().find_commit(id).expect("a commit")
}

/// An annotated tag carrying the release time, or a light one for a release without a time.
fn add_tag(library: &LibraryRepo, tag: &ReleaseTag, target: &Object) {
    let (repository, name) = (library.repository(), tag.name());
    let added = match tag.released_at {
        Some(time) => repository.tag(&name, target, &tagger(library, time), MESSAGE, false),
        None => repository.tag_lightweight(&name, target, false),
    };
    added.expect("a new tag");
}

/// A tag object to make: the name it records and the time it carries.
struct Annotation<'a> {
    name: &'a str,
    time: i64,
}

/// Makes the tag object on the commit; no reference names it yet.
fn annotate(library: &LibraryRepo, commit: &Commit, annotation: &Annotation) -> Oid {
    let tagger = tagger(library, annotation.time);
    library
        .repository()
        .tag_annotation_create(annotation.name, commit.as_object(), &tagger, MESSAGE)
        .expect("a tag object")
}

/// The library's own user (`LibraryRepo::init` names it) tagging at that second.
fn tagger(library: &LibraryRepo, released_at: i64) -> Signature<'static> {
    let owner = library
        .repository()
        .signature()
        .expect("the library's user");
    let (name, email) = (
        owner.name().expect("a name"),
        owner.email().expect("an email"),
    );
    Signature::new(name, email, &Time::new(released_at, 0)).expect("a signature")
}

fn released_commit(library: &LibraryRepo, name: &str) -> Oid {
    let tag = library
        .repository()
        .find_reference(&tag_reference(name))
        .expect("a release to move");
    tag.peel_to_commit().expect("a release on a commit").id()
}

fn is_outside_grammar(name: &str) -> bool {
    TemplateReference::parse(name).map_or(true, |reference| reference.version().is_none())
}

/// A control character would end the line or the reading of the file, losing every later tag.
fn fits_one_line(name: &str) -> bool {
    !name.chars().any(char::is_control)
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
