//! A release's tag on what no release should be on: a tree, a blob, another reference, or a
//! commit by a tag object that carries no time. Each is one call given the `ReleaseTag` of an
//! honest release, so the name is inside the grammar and only the target is odd.

use std::path::Path;

use git2::ObjectType;

use super::{add_tag, commit_of, tag_reference, ReleaseTag, MESSAGE};
use crate::library_repo::LibraryRepo;
use crate::released_templates::manifest_path;

/// Tags the tree of `tag.commit` instead of the commit: a release that names no commit.
pub fn release_on_tree(library: &LibraryRepo, tag: &ReleaseTag) {
    let tree = commit_of(library, tag.commit).tree().expect("a tree");
    add_tag(library, tag, tree.as_object());
}

/// Tags the template's `template.toml` as it is in `tag.commit`, instead of the commit.
pub fn release_on_blob(library: &LibraryRepo, tag: &ReleaseTag) {
    let tree = commit_of(library, tag.commit).tree().expect("a tree");
    let manifest = tree
        .get_path(Path::new(&manifest_path(tag.template)))
        .expect("the template in the commit");
    let blob = manifest.to_object(library.repository()).expect("a blob");
    add_tag(library, tag, &blob);
}

/// Tags the commit with a tag object that has no tagger line, as other tools may write one: an
/// annotated release without a time. Panics when `tag` names a time, which it could not keep.
pub fn release_without_tagger(library: &LibraryRepo, tag: &ReleaseTag) {
    assert_eq!(tag.released_at, None, "a tag without a tagger has no time");
    let (repository, name) = (library.repository(), tag.name());
    let text = format!(
        "object {}\ntype commit\ntag {name}\n\n{MESSAGE}\n",
        commit_of(library, tag.commit).id()
    );
    let objects = repository.odb().expect("the object store");
    let annotation = objects.write(ObjectType::Tag, text.as_bytes());
    repository
        .reference(
            &tag_reference(&name),
            annotation.expect("a tag object"),
            false,
            MESSAGE,
        )
        .expect("a new tag");
}

/// Makes the release's tag a symbolic reference to the checked-out branch: a release that moves
/// with every commit. Panics when `tag` names a time, which a reference cannot keep.
pub fn release_following_branch(library: &LibraryRepo, tag: &ReleaseTag) {
    assert_eq!(tag.released_at, None, "a symbolic reference has no time");
    let repository = library.repository();
    let head = repository.head().expect("a checked-out branch");
    let branch = head.name().expect("a branch name");
    repository
        .reference_symbolic(&tag_reference(&tag.name()), branch, false, MESSAGE)
        .expect("a new tag");
}
