use ctxm_core::library::LibraryStore;
use tempfile::TempDir;

use super::*;

fn commit_count(path: &Path) -> usize {
    let repository = Repository::open(path).unwrap();
    let mut walk = repository.revwalk().unwrap();
    walk.push_head().unwrap();
    walk.count()
}

#[test]
fn a_new_library_in_new_folders_has_the_layout_and_one_commit() {
    let root = TempDir::new().unwrap();
    let path = root.path().join("a/b/library");
    let library = GitLibrary::create(&path).unwrap();
    assert_eq!(commit_count(&path), 1);
    assert_eq!(library.list_templates(), Ok(vec![]));
    assert!(path.join("local/templates").is_dir() && path.join("local/fragments").is_dir());
}

#[test]
fn an_empty_folder_is_accepted() {
    let root = TempDir::new().unwrap();
    assert!(GitLibrary::create(root.path()).is_ok());
}

#[test]
fn a_second_create_refuses_and_changes_nothing() {
    let root = TempDir::new().unwrap();
    let first = GitLibrary::create(root.path()).unwrap();
    let error = GitLibrary::create(root.path()).err().unwrap();
    assert!(matches!(error, CreateError::Occupied { .. }));
    assert_eq!(
        GitLibrary::open(root.path()).unwrap().commit(),
        first.commit()
    );
}

#[test]
fn a_folder_with_files_and_a_plain_file_are_refused_untouched() {
    let root = TempDir::new().unwrap();
    fs::write(root.path().join("notes.txt"), "mine").unwrap();
    assert!(matches!(
        GitLibrary::create(root.path()),
        Err(CreateError::Occupied { .. })
    ));
    assert!(!root.path().join(".git").exists());
    let file = root.path().join("notes.txt");
    assert!(matches!(
        GitLibrary::create(&file),
        Err(CreateError::Occupied { .. })
    ));
}

#[test]
fn undoing_a_creation_in_new_folders_removes_only_the_new_folders() {
    let root = TempDir::new().unwrap();
    let path = root.path().join("a/b");
    let created = Created::before(&path);
    fs::create_dir_all(path.join("local")).unwrap();
    created.undo(&path);
    assert!(root.path().exists() && !root.path().join("a").exists());
}

#[test]
fn a_dangling_symlink_at_the_location_is_refused_and_survives() {
    let root = TempDir::new().unwrap();
    let link = root.path().join("dangling");
    std::os::unix::fs::symlink("nowhere", &link).unwrap();
    assert!(matches!(
        GitLibrary::create(&link),
        Err(CreateError::Occupied { .. })
    ));
    assert!(fs::symlink_metadata(&link).is_ok());
}

#[test]
fn a_dangling_symlink_as_a_parent_survives_a_failed_creation() {
    let root = TempDir::new().unwrap();
    let link = root.path().join("dangling");
    std::os::unix::fs::symlink("nowhere", &link).unwrap();
    assert!(GitLibrary::create(&link.join("library")).is_err());
    assert!(fs::symlink_metadata(&link).is_ok());
}

#[test]
fn undoing_never_removes_a_symlink_found_on_the_way() {
    let root = TempDir::new().unwrap();
    let link = root.path().join("dangling");
    std::os::unix::fs::symlink("nowhere", &link).unwrap();
    let path = link.join("library");
    Created::before(&path).undo(&path);
    assert!(fs::symlink_metadata(&link).is_ok());
}

#[test]
fn a_file_in_the_way_is_named_not_the_location_below_it() {
    let root = TempDir::new().unwrap();
    let file = root.path().join("file");
    fs::write(&file, "mine").unwrap();
    let error = GitLibrary::create(&file.join("sub")).err().unwrap();
    assert_eq!(error, CreateError::Occupied { path: file });
}

#[test]
fn undoing_a_creation_in_an_empty_folder_keeps_the_folder() {
    let root = TempDir::new().unwrap();
    let created = Created::before(root.path());
    fs::create_dir_all(root.path().join(".git/objects")).unwrap();
    fs::write(root.path().join("local"), "x").unwrap();
    created.undo(root.path());
    assert!(root.path().is_dir());
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
}
