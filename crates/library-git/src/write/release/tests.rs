//! What a stopped release answers once it has taken its steps back: the cause alone when
//! nothing is left, and `Unfinished` naming the tag or the file when taking one back failed.

use std::fs;

use ctxm_core::library::{LeftBehind, NewRelease, ReleaseError, TemplateName, Version, WriteError};
use git2::Repository;

use super::publish::Stopped;
use super::{checked_out_branch, Releasing};
use crate::tests::builder::TestRepository;
use crate::write::manifest_change::ManifestChange;

const PATH: &str = "local/templates/rust/template.toml";
const RELEASED: &str = "[template]\ndescription = \"released\"\n";

fn rust_at_1_0(read_at: String) -> NewRelease {
    NewRelease {
        template: TemplateName::parse("rust").unwrap(),
        version: Version::parse("1.0").unwrap(),
        manifest: RELEASED.to_string(),
        read_at,
    }
}

fn stale() -> ReleaseError {
    ReleaseError::Write(WriteError::Stale {
        read_at: "a".to_string(),
        current: "b".to_string(),
    })
}

/// Runs `taken_back` on a release of `rust` whose text was applied to the working tree, after
/// `before_undo` ran on the repository.
fn taken_back_after(stopped: Stopped, before_undo: impl FnOnce(&Repository)) -> ReleaseError {
    let library = TestRepository::from_fixtures();
    let repository = Repository::open(library.path()).unwrap();
    let (branch, parent) = checked_out_branch(&repository).unwrap();
    let release = rust_at_1_0(parent.id().to_string());
    let change = ManifestChange::new(&repository, parent, "rust").unwrap();
    let releasing = Releasing {
        repository: &repository,
        release: &release,
        branch,
        tag: "rust@1.0".to_string(),
        change,
    };
    let edited = releasing.change.edited(RELEASED.as_bytes()).unwrap();
    releasing.change.apply_to_worktree(&edited).unwrap();
    before_undo(&repository);
    releasing.taken_back(stopped, &edited)
}

fn unfinished(tag: Option<&str>, file: Option<&str>) -> ReleaseError {
    let left = LeftBehind {
        tag: tag.map(str::to_string),
        file: file.map(str::to_string),
    };
    ReleaseError::stopped(&rust_at_1_0(String::new()), stale(), left)
}

// catches: a stop that took everything back answered as unfinished, or with another cause.
#[test]
fn a_stop_taken_back_whole_is_answered_with_its_cause() {
    let stopped = Stopped::before_the_tag(stale());

    let answer = taken_back_after(stopped, |_| {});

    assert_eq!(answer, stale());
}

// catches: a tag left behind answered as the cause alone, whose words say nothing was written,
// or a release named with another template or version than the one that stopped.
#[test]
fn a_tag_left_behind_is_answered_as_unfinished_naming_it() {
    let stopped = Stopped {
        cause: Box::new(stale()),
        tag_left: true,
    };

    let answer = taken_back_after(stopped, |_| {});

    assert_eq!(answer, unfinished(Some("rust@1.0"), None));
    assert!(answer
        .to_string()
        .contains("the release `rust@1.0` stopped"));
}

// catches: released text the undo could not take out of the index answered as the cause alone,
// so the owner commits it later without knowing.
#[test]
fn a_file_that_cannot_be_put_back_is_answered_as_unfinished_naming_it() {
    let stopped = Stopped::before_the_tag(stale());
    let hold_index = |repository: &Repository| {
        fs::write(repository.path().join("index.lock"), "").unwrap();
    };

    let answer = taken_back_after(stopped, hold_index);

    assert_eq!(answer, unfinished(None, Some(PATH)));
}
