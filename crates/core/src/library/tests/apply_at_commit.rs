//! Planning an apply in a test: the template is pinned to the commit the request names, as an
//! apply with `--commit` pins it, and any commit opens: one the library does not hold opens as
//! the content the test holds, under the id asked for, so the tests keep the commit ids they
//! were written with. The helpers' names say so (`_any_commit`): a test of a commit the library
//! does not hold (a lost or unknown commit) never plans through them, as it would pass for the
//! wrong reason.

use super::memory_store::MemoryStore;
use crate::apply::{plan_applying_to, ApplyError, ApplyPlan, ApplyRequest, Applying, PinnedApply};
use crate::history::ProjectFiles;
use crate::library::{
    AllReleases, Library, LibraryAtCommit, LibraryStore, OpenCommitError, Release, ReleaseStore,
    StoreError,
};
use crate::update::UpdateTo;

/// The versions port of a library, but a commit the library does not hold opens as the content
/// it holds now, its id as asked (the port promises the full id).
struct EveryCommitIsNow<'a> {
    releases: &'a dyn ReleaseStore,
    now: &'a dyn LibraryStore,
}

impl ReleaseStore for EveryCommitIsNow<'_> {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        self.releases.list_releases(template)
    }

    fn list_all_releases(&self) -> Result<AllReleases, StoreError> {
        self.releases.list_all_releases()
    }

    fn open_commit(&self, commit: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError> {
        if let Some(held) = self.releases.open_commit(commit)? {
            return Ok(Some(held));
        }
        Ok(Some(LibraryAtCommit {
            commit: commit.to_string(),
            library: Box::new(Held(self.now)),
        }))
    }
}

/// A library store lent to a commit that opens as it.
struct Held<'a>(&'a dyn LibraryStore);

impl LibraryStore for Held<'_> {
    fn read_template(&self, name: &str) -> Result<Option<String>, StoreError> {
        self.0.read_template(name)
    }

    fn fragment_exists(&self, path: &str) -> Result<bool, StoreError> {
        self.0.fragment_exists(path)
    }

    fn read_fragment(&self, path: &str) -> Result<Option<Vec<u8>>, StoreError> {
        self.0.read_fragment(path)
    }

    fn is_executable(&self, path: &str) -> Result<bool, StoreError> {
        self.0.is_executable(path)
    }

    fn list_fragment_files(&self, directory: &str) -> Result<Vec<String>, StoreError> {
        self.0.list_fragment_files(directory)
    }

    fn list_templates(&self) -> Result<Vec<String>, StoreError> {
        self.0.list_templates()
    }

    fn read_preset(&self, name: &str) -> Result<Option<String>, StoreError> {
        self.0.read_preset(name)
    }

    fn list_presets(&self) -> Result<Vec<String>, StoreError> {
        self.0.list_presets()
    }
}

/// The plan of applying `request.template` at `request.commit` of `library`, as the first
/// template or added.
pub(crate) fn plan_applying_at_any_commit(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    request: &ApplyRequest,
) -> Result<Applying, ApplyError> {
    let releases = EveryCommitIsNow {
        releases: library.releases,
        now: library.store,
    };
    let library = Library {
        releases: &releases,
        ..library
    };
    let to = UpdateTo::Commit(request.commit.to_string());
    let pinned = PinnedApply {
        request: *request,
        to,
    };
    plan_applying_to(library, project, &pinned)
}

/// The plan of the project's first template, applied at `request.commit` of `library`.
pub(crate) fn plan_first_at_any_commit(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    request: &ApplyRequest,
) -> Result<ApplyPlan, ApplyError> {
    match plan_applying_at_any_commit(library, project, request)? {
        Applying::First(plan) => Ok(plan),
        Applying::Added(_) => panic!("the project has a template already"),
    }
}

/// `plan_applying_at_any_commit` in a library of the content alone, with no release.
pub(crate) fn plan_applying_in_any_commit(
    store: &MemoryStore,
    project: &dyn ProjectFiles,
    request: &ApplyRequest,
) -> Result<Applying, ApplyError> {
    plan_applying_at_any_commit(Library::of(store), project, request)
}

/// `plan_first_at_any_commit` in a library of the content alone, with no release.
pub(crate) fn plan_first_in_any_commit(
    store: &MemoryStore,
    project: &dyn ProjectFiles,
    request: &ApplyRequest,
) -> Result<ApplyPlan, ApplyError> {
    plan_first_at_any_commit(Library::of(store), project, request)
}
