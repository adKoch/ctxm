//! A release the library cannot read whole. Its tag cannot be followed to a commit: a tag file
//! naming an object the library lacks, a tag file holding no reference at all, a tag object whose
//! stored bytes are broken. Or its tag and commit are whole and what the commit holds is not: a
//! `template.toml` whose stored bytes are broken, a tree that is gone.
//! Each is written as the files a crash, a bad copy or a hand edit leave, never through git,
//! which refuses to make them.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use git2::Oid;

use super::{add_tag, commit_of, release_name, tag_reference, ReleaseTag};
use crate::library_repo::{manifest_path, LibraryRepo};

/// What a tag file holds when it holds no reference: neither an id nor `ref: <name>`.
const DAMAGED_TAG_FILE: &str = "not a reference\n";

/// Writes the release's tag file naming `tag.commit`, an id the library holds no object for.
/// Panics when the library holds one, or when `tag` names a time: no tag object keeps it.
pub fn release_on_missing_object(library: &LibraryRepo, tag: &ReleaseTag) {
    assert_eq!(tag.released_at, None, "a missing object keeps no time");
    let id = Oid::from_str(tag.commit).expect("an id");
    let objects = library.repository().odb().expect("the object store");
    assert!(!objects.exists(id), "{id} is an object of the library");
    write_tag_file(library, &tag.name(), &format!("{id}\n"));
}

/// Writes the tag file of the template's release of that version with text that is no reference,
/// over a tag file of that name if there is one. A line of `packed-refs` with the name stays.
pub fn release_in_damaged_file(library: &LibraryRepo, template: &str, version: &str) {
    write_tag_file(library, &release_name(template, version), DAMAGED_TAG_FILE);
}

/// Tags the commit with a tag object, then breaks the object's stored bytes. Panics unless
/// `tag` names a time: a tag made without one has no object to break.
pub fn release_on_damaged_object(library: &LibraryRepo, tag: &ReleaseTag) {
    assert!(tag.released_at.is_some(), "only a tag object can be broken");
    add_tag(library, tag, commit_of(library, tag.commit).as_object());
    let reference = library
        .repository()
        .find_reference(&tag_reference(&tag.name()));
    let annotation = reference.expect("the new tag").target().expect("an id");
    let file = loose_object_file(library, annotation);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).expect("writable object");
    fs::write(file, b"not a git object").expect("object broken");
}

/// Breaks the stored bytes of `template`'s `template.toml` as `commit` holds it, so that nothing
/// can read the template there although a release tag still names the commit. git keeps equal
/// bytes once, so every other commit holding the same `template.toml` is broken with it: a test
/// that reads one of those commits gives the file there bytes of its own.
pub fn damage_manifest(library: &LibraryRepo, template: &str, commit: &str) {
    let tree = commit_of(library, commit).tree().expect("a tree");
    let manifest = tree
        .get_path(std::path::Path::new(&manifest_path(template)))
        .expect("the template in the commit");
    let file = loose_object_file(library, manifest.id());
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).expect("writable object");
    fs::write(file, b"not a git object").expect("object broken");
}

/// Takes the tree of the commit the release marks out of the library's objects, so the release
/// is listed (its tag and commit are whole) and cannot be opened, as after a bad copy of the
/// library; returns the lost tree's id. Panics unless the tree is a loose object.
pub fn lose_release_tree(library: &LibraryRepo, template: &str, version: &str) -> String {
    let release = tag_reference(&release_name(template, version));
    let tree = library
        .repository()
        .revparse_single(&format!("{release}^{{tree}}"));
    let tree = tree.expect("the release's tree").id();
    fs::remove_file(loose_object_file(library, tree)).expect("a loose tree");
    tree.to_string()
}

fn write_tag_file(library: &LibraryRepo, name: &str, text: &str) {
    let file = library.repository().path().join(tag_reference(name));
    fs::create_dir_all(file.parent().expect("a folder")).expect("tag folders");
    fs::write(file, text).expect("tag file written");
}

/// Where git keeps a new object: `objects/<first two digits>/<the rest>`.
fn loose_object_file(library: &LibraryRepo, id: Oid) -> PathBuf {
    let digits = id.to_string();
    let objects = library.repository().path().join("objects");
    objects.join(&digits[..2]).join(&digits[2..])
}
