use std::path::{Path, PathBuf};

use ctxm_core::library::escaped;
use tempfile::TempDir;

use crate::{GitLibrary, OpenError};

use super::builder::TestRepository;

#[test]
fn a_path_that_is_not_a_repository_is_named_in_the_error() {
    let directory = TempDir::new().unwrap();

    let error = GitLibrary::open(directory.path()).err().unwrap();

    assert!(matches!(error, OpenError::NotARepository { .. }));
    assert!(error
        .to_string()
        .contains(&directory.path().display().to_string()));
}

/// A library location whose name is not UTF-8 and holds an escape character.
#[cfg(unix)]
fn not_utf8_path(directory: &TempDir) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    directory
        .path()
        .join(std::ffi::OsStr::from_bytes(b"lib\xff\x1b[31m"))
}

/// The path as the CLI and the preview print it: invalid bytes as U+FFFD, then escaped.
#[cfg(unix)]
fn shown(path: &Path) -> String {
    format!("\"{}\"", escaped(&path.to_string_lossy()))
}

#[cfg(unix)]
#[test]
fn a_path_that_is_not_utf8_is_named_as_the_cli_prints_paths() {
    let directory = TempDir::new().unwrap();
    let path = not_utf8_path(&directory);

    let message = GitLibrary::open(&path).err().unwrap().to_string();

    assert!(message.contains(&shown(&path)), "{message}");
}

#[cfg(unix)]
#[test]
fn an_occupied_path_that_is_not_utf8_is_named_as_the_cli_prints_paths() {
    let directory = TempDir::new().unwrap();
    let path = not_utf8_path(&directory);
    std::fs::write(&path, "a file").unwrap();

    let message = GitLibrary::create(&path).err().unwrap().to_string();

    assert!(message.contains(&shown(&path)), "{message}");
}

#[test]
fn a_missing_path_is_named_in_the_error() {
    let missing = TempDir::new().unwrap().path().join("gone");

    let error = GitLibrary::open(&missing).err().unwrap();

    assert!(error.to_string().contains(&missing.display().to_string()));
}

#[test]
fn a_commit_that_does_not_exist_is_named_in_the_error() {
    let repository = TestRepository::from_fixtures();
    let unknown = "0123456789abcdef0123456789abcdef01234567";

    let error = GitLibrary::open_at(repository.path(), unknown)
        .err()
        .unwrap();

    assert!(matches!(error, OpenError::UnknownCommit { .. }));
    assert!(error.to_string().contains(unknown));
}

#[test]
fn a_repository_without_commits_has_no_current_commit() {
    let repository = TestRepository::empty();

    let error = GitLibrary::open(repository.path()).err().unwrap();

    assert!(matches!(error, OpenError::UnknownCommit { .. }));
}

#[test]
fn an_abbreviated_commit_id_pins_the_commit() {
    let repository = TestRepository::from_fixtures();
    let full = repository.library().commit();

    let library = repository.library_at(&full[..10]);

    assert_eq!(library.commit(), full);
}

/// An `OpenError` that becomes the reason of a failed `create` escaped its names already: it goes
/// in as it is, so a backslash or a quote is never escaped a second time.
#[test]
fn an_open_error_becomes_a_create_reason_escaped_only_once() {
    let path = PathBuf::from("lib\u{1b}[31m\"x\\y");
    let error = OpenError::NotARepository {
        path: path.clone(),
        reason: "could not find \"lib\"".to_string(),
    };

    let created = crate::create::not_opened(&path, &error).to_string();

    let reason = error.to_string();
    assert!(reason.contains("\\\""), "the premise: {reason}");
    assert!(created.ends_with(&format!(": {reason}")), "{created}");
    assert!(!created.contains("\\\\\\\""), "{created}");
}

/// Git's reason for a failed `create` quotes the location: it is escaped once, like the path.
#[cfg(unix)]
#[test]
fn a_reason_that_quotes_the_location_of_a_new_library_is_escaped_once() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    let root = TempDir::new().unwrap();
    let location = root.path().join("lib\u{1b}[31m");
    fs::create_dir(&location).unwrap();
    fs::set_permissions(&location, fs::Permissions::from_mode(0o555)).unwrap();

    let error = GitLibrary::create(&location).err().unwrap();
    fs::set_permissions(&location, fs::Permissions::from_mode(0o755)).unwrap();

    let message = error.to_string();
    let shown = escaped(&location.to_string_lossy());
    assert!(!message.contains('\u{1b}'), "{message}");
    assert_eq!(message.matches(&shown).count(), 2, "{message}");
}
