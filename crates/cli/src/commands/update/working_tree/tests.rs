use std::fs;
use std::path::Path;

use git2::{IndexAddOption, Signature};
use tempfile::TempDir;

use super::*;

/// A repository with `api/a.md` and `cli/b.md` committed.
fn committed_repository() -> TempDir {
    committed_repository_of(&["api/a.md", "cli/b.md"])
}

/// A repository with each of `paths` committed, a line of text in each.
fn committed_repository_of(paths: &[&str]) -> TempDir {
    let folder = tempfile::tempdir().expect("temp folder");
    let repository = Repository::init(folder.path()).expect("git init");
    paths.iter().for_each(|path| write(folder.path(), path));
    let mut index = repository.index().expect("index");
    index
        .add_all(paths.iter(), IndexAddOption::DISABLE_PATHSPEC_MATCH, None)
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

fn write(folder: &Path, path: &str) {
    let file = folder.join(path);
    fs::create_dir_all(file.parent().expect("a parent")).expect("folder");
    fs::write(file, format!("{path}\n")).expect("written");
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
fn an_untracked_file_outside_the_history_folder_is_uncommitted() {
    let repository = committed_repository();
    write(repository.path(), "api/new.md");
    assert_eq!(working_tree(repository.path()), WorkingTree::Uncommitted);
    let api = repository.path().join("api");
    assert_eq!(working_tree(&api), WorkingTree::Uncommitted);
}

#[test]
fn an_untracked_history_folder_does_not_count() {
    let repository = committed_repository();
    write(repository.path(), ".ctxm/history.toml");
    write(repository.path(), "api/.ctxm/history.toml");
    assert_eq!(working_tree(repository.path()), WorkingTree::Committed);
    let api = repository.path().join("api");
    assert_eq!(working_tree(&api), WorkingTree::Committed);
}

#[test]
fn an_untracked_project_folder_with_only_its_history_does_not_count() {
    let repository = committed_repository();
    write(repository.path(), "web/.ctxm/history.toml");
    let web = repository.path().join("web");
    assert_eq!(working_tree(&web), WorkingTree::Committed);
    write(repository.path(), "web/CLAUDE.md");
    assert_eq!(working_tree(&web), WorkingTree::Uncommitted);
}

#[test]
fn the_untracked_history_of_a_nested_project_does_not_count() {
    let repository = committed_repository();
    write(repository.path(), "api/docs/.ctxm/history.toml");
    let api = repository.path().join("api");
    assert_eq!(working_tree(&api), WorkingTree::Committed);
}

#[test]
fn an_edited_tracked_history_file_counts() {
    let repository = committed_repository_of(&["api/.ctxm/history.toml"]);
    fs::write(repository.path().join("api/.ctxm/history.toml"), "edited\n").expect("edited");
    let api = repository.path().join("api");
    assert_eq!(working_tree(&api), WorkingTree::Uncommitted);
}

#[test]
fn a_project_folder_named_with_glob_characters_is_matched_literally() {
    for (project, sibling) in [("a*", "ab"), ("a?", "ab"), ("[ab]", "a")] {
        let repository =
            committed_repository_of(&[&format!("{project}/one.md"), &format!("{sibling}/two.md")]);
        fs::write(repository.path().join(sibling).join("two.md"), "edited\n").expect("edited");
        let folder = repository.path().join(project);
        assert_eq!(working_tree(&folder), WorkingTree::Committed, "{project}");
    }
}
