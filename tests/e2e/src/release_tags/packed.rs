//! Tags as lines of `packed-refs`, the file git moves references into (`git pack-refs`). A line
//! is written without asking git whether the name is allowed, so it can hold what git refuses
//! to create. The file is kept as git writes it: the header, the names in order, one line per
//! name and the peel line below each annotated tag. A reader trusts the header, so a file that
//! broke its promises would hide tags for a reason no case is about.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use git2::{Oid, Repository};

use crate::library_repo::LibraryRepo;

/// What git writes first: every annotated tag has its peel line, and the names are sorted.
const HEADER: &str = "# pack-refs with: peeled fully-peeled sorted ";

/// Adds the tag `reference_name` (`refs/tags/<name>`) naming `target` to the library's
/// `packed-refs`, in place of a line of the same name.
pub(super) fn pack_tag(library: &LibraryRepo, reference_name: &str, target: Oid) {
    let file = library.repository().path().join("packed-refs");
    let mut packed = read_packed(&file);
    packed.insert(reference_name.to_string(), target);
    fs::write(file, text_of(library.repository(), &packed)).expect("packed-refs written");
}

/// The references the file holds, by name: a `BTreeMap` keeps them in git's order (by bytes).
fn read_packed(file: &Path) -> BTreeMap<String, Oid> {
    if !file.exists() {
        return BTreeMap::new();
    }
    let text = fs::read_to_string(file).expect("packed-refs read");
    text.lines().filter_map(packed_reference).collect()
}

/// `<id> <name>`. The header (`#`) and the peel lines (`^`) are not read: both are written anew.
fn packed_reference(line: &str) -> Option<(String, Oid)> {
    if line.starts_with(['#', '^']) {
        return None;
    }
    let (id, name) = line.split_once(' ').expect("an id and a name");
    Some((name.to_string(), Oid::from_str(id).expect("an id")))
}

fn text_of(repository: &Repository, packed: &BTreeMap<String, Oid>) -> String {
    let mut text = format!("{HEADER}\n");
    for (name, target) in packed {
        text.push_str(&format!("{target} {name}\n"));
        if let Some(peeled) = peeled(repository, *target) {
            text.push_str(&format!("^{peeled}\n"));
        }
    }
    text
}

/// What an annotated tag ends at, or `None` for a reference that names no tag object.
fn peeled(repository: &Repository, target: Oid) -> Option<Oid> {
    let annotation = repository.find_tag(target).ok()?;
    Some(annotation.peel().expect("a tagged object").id())
}
