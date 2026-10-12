use std::fs;

use git2::{IndexAddOption, Signature};
use tempfile::TempDir;

use super::*;

/// A repository with `api/a.md` and `cli/b.md` committed.
fn committed_repository() -> TempDir {
    let folder = tempfile::tempdir().expect("temp folder");
    let repository = Repository::init(folder.path()).expect("git init");
    for (path, text) in [("api/a.md", "a\n"), ("cli/b.md", "b\n")] {
        let file = folder.path().join(path);
        fs::create_dir_all(file.parent().expect("a parent")).expect("folder");
        fs::write(file, text).expect("written");
    }
    let mut index = repository.index().expect("index");
    let everything = ["*"].iter();
    index
        .add_all(everything, IndexAddOption::DEFAULT, None)
        .expect("added");
    index.write().expect("index written");
    let tree = repository
        .find_tree(index.write_tree().expect("tree"))
        .expect("tree");
    let author = Signature::now("test", "test@localhost").expect("signature");
    repository
        .commit(Some("HEAD"), &author, &author, "first", &tree, &[])
        .expect("committed");
    folder
}

#[test]
fn a_folder_outside_git_counts_as_committed() {
    let folder = tempfile::tempdir().expect("temp folder");
    assert_eq!(working_tree(folder.path()), WorkingTree::Committed);
}

#[test]
fn an_edited_tracked_file_is_uncommitted() {
    let repository = committed_repository();
    assert_eq!(working_tree(repository.path()), WorkingTree::Committed);
    fs::write(repository.path().join("api/a.md"), "edited\n").expect("edited");
    assert_eq!(working_tree(repository.path()), WorkingTree::Uncommitted);
}

#[test]
fn only_the_project_folder_of_a_larger_repository_counts() {
    let repository = committed_repository();
    fs::write(repository.path().join("api/a.md"), "edited\n").expect("edited");
    let api = repository.path().join("api");
    assert_eq!(working_tree(&api), WorkingTree::Uncommitted);
    let cli = repository.path().join("cli");
    assert_eq!(working_tree(&cli), WorkingTree::Committed);
}

#[test]
fn an_untracked_file_does_not_count() {
    let repository = committed_repository();
    fs::write(repository.path().join("api/new.md"), "new\n").expect("written");
    assert_eq!(working_tree(repository.path()), WorkingTree::Committed);
}
