use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;

use super::read;

fn file(folder: &Path, path: &str, bytes: &[u8]) {
    let path = folder.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn refusal(folder: &Path) -> String {
    match read(folder) {
        Ok(fragments) => panic!("read {} files", fragments.len()),
        Err(error) => error.to_string(),
    }
}

#[test]
fn every_file_at_any_depth_is_read_at_its_path_sorted() {
    let folder = tempfile::tempdir().unwrap();
    file(folder.path(), "scripts/check.sh", b"#!/bin/sh\n");
    file(folder.path(), "CLAUDE.md", b"# Notes\n");
    file(folder.path(), ".claude/agents/worker.md", b"# Worker\n");
    let fragments = read(folder.path()).unwrap();
    let paths: Vec<&str> = fragments.iter().map(|one| one.path.as_str()).collect();
    assert_eq!(
        paths,
        [".claude/agents/worker.md", "CLAUDE.md", "scripts/check.sh"]
    );
    assert_eq!(fragments[1].bytes, b"# Notes\n");
}

#[test]
fn the_executable_bit_of_each_file_is_kept() {
    let folder = tempfile::tempdir().unwrap();
    file(folder.path(), "check.sh", b"exit 0\n");
    file(folder.path(), "notes.txt", b"n\n");
    let script = folder.path().join("check.sh");
    fs::set_permissions(script, fs::Permissions::from_mode(0o755)).unwrap();
    let executable: Vec<bool> = read(folder.path())
        .unwrap()
        .iter()
        .map(|one| one.executable)
        .collect();
    assert_eq!(executable, [true, false]);
}

#[test]
fn a_symbolic_link_inside_is_refused_not_followed() {
    let folder = tempfile::tempdir().unwrap();
    file(folder.path(), "real/a.md", b"# A\n");
    symlink(folder.path().join("real"), folder.path().join("linked")).unwrap();
    let refused = refusal(folder.path());
    assert!(refused.contains("linked\" is a symbolic link"), "{refused}");
}

#[test]
fn a_folder_without_files_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("empty")).unwrap();
    assert!(refusal(folder.path()).contains("has no files"));
}
