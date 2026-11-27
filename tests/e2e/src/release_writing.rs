//! Releases stored through the git adapter as an entry point stores them (REQ-010 §2.2): planned
//! by the core over the library as it is, then given to `ReleaseWriter::store_release`. A refusal
//! is checked against every file of the repository folder, `.git` included; a failure after the
//! commit, which leaves unreferenced objects behind, against `LibraryState`: the branch, the
//! tags, and the index and working tree as git reports them.

use std::collections::BTreeMap;
use std::fs;

use ctxm_core::library::{
    plan_release, Library, NewRelease, Release, ReleaseError, ReleaseRequest, ReleaseWriter,
};

use crate::apply_sandbox::snapshot_of;
use crate::library_repo::{manifest_path, LibraryRepo};
use crate::released_templates::coding_released;

/// The release the core plans for the template at that version, read at the library's head.
/// Panics when the core refuses it: a case of the store needs a release the core would store.
pub fn planned(library: &LibraryRepo, template: &str, version: &str) -> NewRelease {
    let adapter = library.open();
    let read_at = adapter.commit();
    let request = ReleaseRequest {
        template,
        version,
        read_at: &read_at,
    };
    let plan = plan_release(Library::of(&adapter), &request)
        .unwrap_or_else(|error| panic!("{template}@{version}: {error}"));
    plan.release().clone()
}

/// Stores the release through a library opened now.
pub fn store(library: &LibraryRepo, release: &NewRelease) -> Result<Release, ReleaseError> {
    library.open().store_release(release)
}

/// The refusal of storing the release, once it is shown to have written nothing, byte for byte.
pub fn refused_writing_nothing(library: &LibraryRepo, release: &NewRelease) -> ReleaseError {
    let before = snapshot_of(library.path());
    let refused = store(library, release).expect_err("the release is refused");
    assert_eq!(snapshot_of(library.path()), before, "the refusal wrote");
    refused
}

/// What a write that failed must leave as it was.
#[derive(Debug, PartialEq, Eq)]
pub struct LibraryState {
    /// The branch's tip.
    pub head: String,
    /// Every tag, with the object it names.
    pub tags: BTreeMap<String, String>,
    /// `LibraryRepo::status_lines`: the index and the working tree as git compares them.
    pub status: Vec<String>,
    /// Every file of the working tree with its bytes.
    pub files: BTreeMap<String, Vec<u8>>,
}

/// The library's state now.
pub fn state_of(library: &LibraryRepo) -> LibraryState {
    LibraryState {
        head: library.head(),
        tags: tags_of(library),
        status: library.status_lines(),
        files: files_of(library),
    }
}

fn tags_of(library: &LibraryRepo) -> BTreeMap<String, String> {
    let repository = library.repository();
    let tags = repository
        .references_glob("refs/tags/*")
        .expect("the tags listed");
    let named = tags.flatten().map(|tag| {
        let name = tag.name().expect("a UTF-8 name").to_string();
        (name, tag.target().expect("a direct tag").to_string())
    });
    named.collect()
}

fn files_of(library: &LibraryRepo) -> BTreeMap<String, Vec<u8>> {
    let paths = library.working_tree_files().into_iter();
    let read = paths.map(|path| {
        let bytes = fs::read(library.path().join(&path)).expect("a file of the working tree");
        (path.to_string_lossy().into_owned(), bytes)
    });
    read.collect()
}

/// The text of the template's `template.toml` in the working tree.
pub fn manifest_on_disk(library: &LibraryRepo, template: &str) -> String {
    let file = library.path().join(manifest_path(template));
    fs::read_to_string(file).expect("the template's file")
}

/// `game`'s `template.toml` as released by `game_linking_coding`'s library: its link names the
/// version that was the latest of `coding`.
pub const GAME_RELEASED: &str = "[[entry]]\nlink = \"coding@2.0\"\n";

/// `coding` released at 2.0, and `game` linking it without a version, never released: releasing
/// `game` changes its `template.toml` to `GAME_RELEASED`.
pub fn game_linking_coding() -> LibraryRepo {
    let (library, _) = coding_released();
    let linking = "[[entry]]\nlink = \"coding\"\n";
    library.write(&manifest_path("game"), linking.as_bytes());
    library.commit_all("game links coding");
    library
}
