//! Test support: throwaway library repositories built with `git2` in a temporary directory,
//! never with the `git` binary.

use std::fs;
use std::path::Path;

use git2::{IndexAddOption, Repository, Signature, Time};
use tempfile::TempDir;

use crate::GitLibrary;

/// The second every commit of `commit_all` is signed at, so the same files, message and parents
/// give the same commit id on every run, and no test fails for the clock's choice of an id.
pub(super) const FIXED_SECOND: i64 = 1_700_000_000;

pub struct TestRepository {
    pub(super) directory: TempDir,
    pub(super) repository: Repository,
}

impl TestRepository {
    pub fn empty() -> Self {
        let directory = TempDir::new().expect("temporary directory");
        let repository = Repository::init(directory.path()).expect("init repository");
        Self {
            directory,
            repository,
        }
    }

    /// The fixture library of `tests/fixtures/library/`, laid out under `local/` and committed.
    pub fn from_fixtures() -> Self {
        let repository = Self::empty();
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/library");
        copy_folder(
            &fixtures.join("templates"),
            &repository.path().join("local/templates"),
        );
        copy_folder(
            &fixtures.join("fragments"),
            &repository.path().join("local/fragments"),
        );
        repository.commit_all("fixture library");
        repository
    }

    pub fn path(&self) -> &Path {
        self.directory.path()
    }

    /// Writes a file into the working tree only; nothing is staged or committed.
    pub fn write(&self, path: &str, content: &str) {
        let target = self.path().join(path);
        fs::create_dir_all(target.parent().expect("parent")).expect("create folders");
        fs::write(target, content).expect("write file");
    }

    #[cfg(unix)]
    pub fn symlink(&self, link: &str, points_to: &str) {
        let target = self.path().join(link);
        fs::create_dir_all(target.parent().expect("parent")).expect("create folders");
        std::os::unix::fs::symlink(points_to, target).expect("symlink");
    }

    /// Commits everything in the working tree, signed at `FIXED_SECOND`, and returns the new
    /// commit id.
    pub fn commit_all(&self, message: &str) -> String {
        let mut index = self.repository.index().expect("index");
        index
            .add_all(["*"], IndexAddOption::DEFAULT, None)
            .expect("stage");
        index.update_all(["*"], None).expect("stage removals");
        index.write().expect("write index");
        let tree = self
            .repository
            .find_tree(index.write_tree().expect("tree"))
            .expect("tree");
        let parents: Vec<_> = self.head_commit().into_iter().collect();
        let parents: Vec<_> = parents.iter().collect();
        let author = signed_at(FIXED_SECOND);
        let id = self
            .repository
            .commit(Some("HEAD"), &author, &author, message, &tree, &parents)
            .expect("commit");
        id.to_string()
    }

    pub(super) fn head_commit(&self) -> Option<git2::Commit<'_>> {
        self.repository.head().ok()?.peel_to_commit().ok()
    }

    /// Makes a branch with this name point at `commit`.
    pub fn branch(&self, name: &str, commit: &str) {
        let commit = self
            .repository
            .find_commit(commit.parse().expect("id"))
            .expect("commit");
        self.repository.branch(name, &commit, true).expect("branch");
    }

    pub fn library_at(&self, commit: &str) -> GitLibrary {
        GitLibrary::open_at(self.path(), commit).expect("open library")
    }

    pub fn library(&self) -> GitLibrary {
        GitLibrary::open(self.path()).expect("open library")
    }
}

/// The tests' signature, at this second.
pub(super) fn signed_at(second: i64) -> Signature<'static> {
    Signature::new("test", "test@example.com", &Time::new(second, 0)).expect("signature")
}

fn copy_folder(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("create folder");
    for entry in fs::read_dir(from).expect("read folder") {
        let path = entry.expect("entry").path();
        let target = to.join(path.file_name().expect("name"));
        if path.is_dir() {
            copy_folder(&path, &target);
        } else {
            fs::copy(&path, &target).expect("copy file");
        }
    }
}
