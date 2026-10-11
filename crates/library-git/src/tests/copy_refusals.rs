//! A copy that cannot be made leaves the library, index and working tree exactly as they were.

use ctxm_core::library::{escaped, CopyPlan, LibraryWriter, NewFragment, WriteError};

use super::builder::TestRepository;
use super::copy_commit::{copy, plan_for};

/// What a refused copy must not change.
struct Snapshot {
    head: String,
    status: Vec<String>,
    files: Vec<String>,
}

impl Snapshot {
    fn of(repository: &TestRepository) -> Self {
        Self {
            head: repository.head_id(),
            status: repository.status(),
            files: repository.working_files(),
        }
    }

    fn assert_unchanged(&self, repository: &TestRepository) {
        assert_eq!(self.head, repository.head_id());
        assert_eq!(self.status, repository.status());
        assert_eq!(self.files, repository.working_files());
    }
}

fn refused(repository: &TestRepository, plan: &CopyPlan) -> WriteError {
    let snapshot = Snapshot::of(repository);
    let error = repository.library().store_copy(plan).unwrap_err();
    snapshot.assert_unchanged(repository);
    error
}

fn plan(repository: &TestRepository) -> CopyPlan {
    plan_for(&repository.library(), "my-game", &["rust", "game"])
}

#[test]
fn an_untracked_file_on_a_new_path_is_never_overwritten() {
    let repository = TestRepository::from_fixtures();
    repository.write("local/fragments/my-game/rust/rustfmt.toml", "mine");
    let plan = plan(&repository);

    let error = refused(&repository, &plan);

    assert!(matches!(error, WriteError::Occupied(_)));
    assert_eq!(
        repository.read("local/fragments/my-game/rust/rustfmt.toml"),
        "mine"
    );
}

#[test]
fn a_staged_file_on_a_new_path_refuses_the_copy() {
    let repository = TestRepository::from_fixtures();
    let plan = plan(&repository);
    repository.write("local/templates/my-game/template.toml", "staged");
    repository.stage("local/templates/my-game/template.toml");

    let error = refused(&repository, &plan);

    assert!(matches!(error, WriteError::Occupied(_)));
}

#[test]
fn a_template_committed_since_the_pin_refuses_the_copy() {
    let repository = TestRepository::from_fixtures();
    let plan = plan(&repository);
    repository.write("local/templates/my-game/template.toml", "");
    repository.commit_all("someone else added my-game");

    let error = refused(&repository, &plan);

    assert!(matches!(error, WriteError::Occupied(_)));
}

#[test]
fn a_file_where_a_folder_is_needed_refuses_the_copy() {
    let repository = TestRepository::from_fixtures();
    let plan = plan(&repository);
    repository.write("local/fragments/my-game", "a file");

    let error = refused(&repository, &plan);

    assert!(matches!(error, WriteError::Occupied(_)));
}

#[cfg(unix)]
#[test]
fn a_symlinked_folder_is_not_written_through() {
    let repository = TestRepository::from_fixtures();
    let plan = plan(&repository);
    let outside = tempfile::TempDir::new().unwrap();
    repository.symlink("local/fragments/my-game", outside.path().to_str().unwrap());

    let error = refused(&repository, &plan);

    assert!(matches!(error, WriteError::Occupied(_)));
    assert_eq!(std::fs::read_dir(outside.path()).unwrap().count(), 0);
}

#[test]
fn a_plan_with_an_unsafe_path_is_refused_before_anything_happens() {
    let repository = TestRepository::from_fixtures();
    let mut plan = plan(&repository);
    plan.fragments.push(NewFragment {
        path: "../../escape".to_string(),
        bytes: b"x".to_vec(),
        executable: false,
    });

    let error = refused(&repository, &plan);

    assert!(matches!(error, WriteError::Failed(_)));
}

#[test]
fn an_unsafe_path_with_a_hostile_name_is_named_as_the_preview_prints_it() {
    let hostile = "it's \"a\"\x1b[31m\u{202E}.md";
    let repository = TestRepository::from_fixtures();
    let mut plan = plan(&repository);
    plan.fragments.push(NewFragment {
        path: hostile.to_string(),
        bytes: b"x".to_vec(),
        executable: false,
    });

    let message = refused(&repository, &plan).to_string();

    assert!(message.contains(&format!("the path `{}`", escaped(hostile))));
}

#[test]
fn a_second_copy_of_the_same_name_is_refused_by_the_writer_too() {
    let repository = TestRepository::from_fixtures();
    let stale = plan(&repository);
    copy(&repository, "my-game", &["rust", "game"]);

    let error = refused(&repository, &stale);

    assert!(matches!(error, WriteError::Occupied(_)));
}
