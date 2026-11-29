//! Abuse cases of the staged write (`.claude/rules/network-security.md` 13): whatever is already
//! at the staged path is refused and kept, and the real file is unchanged.

use std::os::unix::fs::symlink;

use super::*;

/// A folder holding the real file with its old text, and the staged path this process would use.
fn real_file() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let real = directory.path().join("config.toml");
    fs::write(&real, "old\n").unwrap();
    let staged = staged_path(&real);
    (directory, real, staged)
}

fn assert_refused_as_in_the_way(result: std::io::Result<()>, staged: &Path) {
    let error = result.unwrap_err();
    let message = error.to_string();
    assert_eq!(error.kind(), ErrorKind::AlreadyExists);
    assert!(
        message.contains(&shown(staged)) && !message.contains('\n'),
        "{message}"
    );
}

// catches: a planted file at the staged path deleted by the failed write.
#[test]
fn a_planted_file_at_the_staged_path_is_refused_and_kept() {
    let (_directory, real, staged) = real_file();
    fs::write(&staged, "planted\n").unwrap();
    assert_refused_as_in_the_way(replace(&real, "new\n", None), &staged);
    assert_eq!(fs::read_to_string(&staged).unwrap(), "planted\n");
    assert_eq!(fs::read_to_string(&real).unwrap(), "old\n");
}

// catches: a planted link at the staged path deleted, or its target outside written.
#[test]
fn a_planted_link_at_the_staged_path_is_refused_and_kept_with_its_target() {
    let (_directory, real, staged) = real_file();
    let outside = tempfile::tempdir().unwrap();
    let target = outside.path().join("victim");
    fs::write(&target, "victim\n").unwrap();
    symlink(&target, &staged).unwrap();
    assert_refused_as_in_the_way(replace(&real, "new\n", None), &staged);
    assert_eq!(fs::read_link(&staged).unwrap(), target);
    assert_eq!(fs::read_to_string(&target).unwrap(), "victim\n");
    assert_eq!(fs::read_to_string(&real).unwrap(), "old\n");
}

// catches: a planted folder at the staged path removed or emptied by the failed write.
#[test]
fn a_planted_folder_at_the_staged_path_is_refused_and_kept() {
    let (_directory, real, staged) = real_file();
    fs::create_dir(&staged).unwrap();
    fs::write(staged.join("inside"), "planted\n").unwrap();
    assert_refused_as_in_the_way(replace(&real, "new\n", None), &staged);
    assert_eq!(
        fs::read_to_string(staged.join("inside")).unwrap(),
        "planted\n"
    );
    assert_eq!(fs::read_to_string(&real).unwrap(), "old\n");
}

// catches: a staged file this run created left behind when the rename into place fails.
#[test]
fn a_failed_rename_removes_the_staged_file_this_run_created() {
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path().join("config.toml");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("kept"), "kept\n").unwrap();
    assert!(replace(&folder, "new\n", None).is_err());
    assert!(fs::symlink_metadata(staged_path(&folder)).is_err());
    assert_eq!(fs::read_to_string(folder.join("kept")).unwrap(), "kept\n");
}
