//! The executable bit of a fragment is read, and kept by a copy (TSK-025). Trees are built with
//! the tree builder, so entries a file system cannot hold (symlinks, submodules) are possible.

use ctxm_core::library::Library;
use std::collections::BTreeMap;

use ctxm_core::library::{
    compose_copy, CopyError, CopyRequest, LibraryError, LibraryStore, LibraryWriter,
};
use git2::{FileMode, Oid, Repository, Signature};

use super::builder::TestRepository;
use crate::GitLibrary;

const REGULAR: i32 = 0o100644;
const EXECUTABLE: i32 = 0o100755;
const SYMLINK: i32 = 0o120000;
const SUBMODULE: i32 = 0o160000;

const TEMPLATE: &str = "[[entry]]\nfragment = \"hooks/check.sh\"\ntarget = \"check.sh\"\n\n\
[[entry]]\nfragment = \"notes.md\"\ntarget = \"notes.md\"\n\n\
[[entry]]\nfragment = \"skills/s\"\ntarget = \".claude/skills/s\"\n";

/// A library whose files are given as (path from the repository root, mode, content).
fn library_of(files: &[(&str, i32, &str)]) -> TestRepository {
    let test = TestRepository::empty();
    let mut folders: BTreeMap<String, Vec<(&str, i32, Oid)>> = BTreeMap::new();
    for (path, mode, content) in files {
        let blob = test.repository.blob(content.as_bytes()).expect("blob");
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        folders
            .entry(folder.to_string())
            .or_default()
            .push((name, *mode, blob));
    }
    let root = build(&test.repository, "", &folders);
    commit(&test.repository, root);
    test
}

fn build(
    repository: &Repository,
    folder: &str,
    folders: &BTreeMap<String, Vec<(&str, i32, Oid)>>,
) -> Oid {
    let mut builder = repository.treebuilder(None).expect("tree builder");
    for (name, mode, id) in folders.get(folder).into_iter().flatten() {
        builder.insert(name, *id, *mode).expect("insert file");
    }
    for child in child_folders(folder, folders) {
        let path = if folder.is_empty() {
            child.clone()
        } else {
            format!("{folder}/{child}")
        };
        let id = build(repository, &path, folders);
        builder
            .insert(&child, id, FileMode::Tree.into())
            .expect("insert folder");
    }
    builder.write().expect("write tree")
}

/// The names of the folders directly below `folder` that hold files, at any depth.
fn child_folders(folder: &str, folders: &BTreeMap<String, Vec<(&str, i32, Oid)>>) -> Vec<String> {
    let prefix = if folder.is_empty() {
        String::new()
    } else {
        format!("{folder}/")
    };
    let mut names: Vec<String> = folders
        .keys()
        .filter_map(|path| path.strip_prefix(&prefix))
        .filter(|rest| !rest.is_empty())
        .map(|rest| rest.split('/').next().unwrap().to_string())
        .collect();
    names.dedup();
    names
}

fn commit(repository: &Repository, tree: Oid) {
    let tree = repository.find_tree(tree).expect("tree");
    let author = Signature::now("test", "test@example.com").expect("signature");
    repository
        .commit(Some("HEAD"), &author, &author, "library", &tree, &[])
        .expect("commit");
    repository
        .checkout_head(Some(git2::build::CheckoutBuilder::new().force()))
        .expect("checkout");
}

fn script_library() -> TestRepository {
    library_of(&[
        ("local/templates/t/template.toml", REGULAR, TEMPLATE),
        ("local/fragments/hooks/check.sh", EXECUTABLE, "#!/bin/sh\n"),
        ("local/fragments/notes.md", REGULAR, "notes\n"),
        ("local/fragments/skills/s/SKILL.md", REGULAR, "skill\n"),
        ("local/fragments/skills/s/run.sh", EXECUTABLE, "#!/bin/sh\n"),
    ])
}

fn copy_of(library: &GitLibrary) -> ctxm_core::library::CopyPlan {
    let request = CopyRequest {
        name: "mine".to_string(),
        sources: vec!["t".to_string()],
        commit: library.commit(),
    };
    compose_copy(Library::of(library), &request).expect("compose")
}

fn mode_in_commit(repository: &Repository, commit: &str, path: &str) -> i32 {
    let commit = repository
        .find_commit(commit.parse().expect("id"))
        .expect("commit");
    let tree = commit.tree().expect("tree");
    let entry = tree.get_path(std::path::Path::new(path)).expect("entry");
    entry.filemode_raw()
}

#[test]
fn reading_reports_the_executable_bit() {
    let test = script_library();
    let library = test.library();

    assert!(library.is_executable("hooks/check.sh").unwrap());
    assert!(!library.is_executable("notes.md").unwrap());
    assert!(!library.is_executable("hooks").unwrap());
    assert!(!library.is_executable("missing.sh").unwrap());
}

#[test]
fn a_copy_keeps_the_executable_bit_in_the_commit() {
    let test = script_library();
    let library = test.library();

    let commit = library.store_copy(&copy_of(&library)).expect("store");

    let modes = |path: &str| mode_in_commit(&test.repository, &commit, path);
    assert_eq!(modes("local/fragments/mine/hooks/check.sh"), EXECUTABLE);
    assert_eq!(modes("local/fragments/mine/skills/s/run.sh"), EXECUTABLE);
    assert_eq!(modes("local/fragments/mine/notes.md"), REGULAR);
    assert_eq!(modes("local/fragments/mine/skills/s/SKILL.md"), REGULAR);
    assert_eq!(modes("local/templates/mine/template.toml"), REGULAR);
}

#[cfg(unix)]
#[test]
fn a_copy_is_executable_on_disk_and_status_is_clean() {
    use std::os::unix::fs::PermissionsExt;
    let test = script_library();
    let library = test.library();

    library.store_copy(&copy_of(&library)).expect("store");

    // The umask decides the plain files' modes; an executable must be exactly its plain sibling's
    // mode plus an execute bit wherever that has a read bit, so a forced 0o755 fails at umask 077.
    let permissions = |path: &str| {
        let metadata = std::fs::metadata(test.path().join(path)).expect("file");
        metadata.permissions().mode()
    };
    let follows_the_umask = |executable: &str, plain: &str| {
        let plain_mode = permissions(plain);
        permissions(executable) == plain_mode | (plain_mode & 0o444) >> 2
    };
    assert!(follows_the_umask(
        "local/fragments/mine/hooks/check.sh",
        "local/fragments/mine/notes.md"
    ));
    assert!(follows_the_umask(
        "local/fragments/mine/skills/s/run.sh",
        "local/fragments/mine/skills/s/SKILL.md"
    ));
    assert_eq!(permissions("local/fragments/mine/notes.md") & 0o111, 0);
    assert!(test.status().is_empty(), "{:?}", test.status());
}

#[test]
fn a_symlink_or_submodule_inside_a_directory_fragment_is_refused_and_nothing_is_written() {
    for odd_mode in [SYMLINK, SUBMODULE] {
        let test = library_of(&[
            ("local/templates/t/template.toml", REGULAR, TEMPLATE),
            ("local/fragments/hooks/check.sh", EXECUTABLE, "x"),
            ("local/fragments/notes.md", REGULAR, "n"),
            ("local/fragments/skills/s/run.sh", EXECUTABLE, "x"),
            ("local/fragments/skills/s/odd", odd_mode, "target"),
        ]);
        let library = test.library();
        let request = CopyRequest {
            name: "mine".to_string(),
            sources: vec!["t".to_string()],
            commit: library.commit(),
        };

        let error = compose_copy(Library::of(&library), &request).unwrap_err();

        assert!(matches!(error, CopyError::Library(LibraryError::Store(_))));
        assert_eq!(test.commit_count(), 1);
        assert!(!test.path().join("local/fragments/mine").exists());
    }
}
