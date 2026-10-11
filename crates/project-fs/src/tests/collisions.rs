//! Two names that open one file on this file system are refused. Linux keeps names apart, so
//! a hard link stands in for a folding file system (`é` as NFC and NFD on APFS).

use std::fs;
use std::path::Path;

use ctxm_core::history::{ProjectError, ProjectFiles};

use super::project::{plan, write, TestProject};
use crate::undo::Rename;

#[test]
fn two_names_of_an_existing_file_are_refused_before_anything_is_written() {
    let project = TestProject::new();
    project.put("a.md", "a");
    project.put("other.md", "o");
    fs::hard_link(project.path("a.md"), project.path("alias.md")).unwrap();
    let before = project.snapshot();

    let changes = vec![
        write("other.md", "O"),
        write("a.md", "A"),
        write("alias.md", "B"),
    ];
    let error = project.adapter().write_all(&plan(changes)).unwrap_err();

    assert_eq!(error, ProjectError::DuplicatePath("alias.md".into()));
    assert_eq!(project.snapshot(), before);
}

/// A rename that, once `first` is in place, gives it a second name `alias`: what a
/// normalizing file system does when the plan names the same new file twice.
fn aliasing(first: &'static str, alias: &'static str, root: &Path) -> Rename {
    let root = root.to_path_buf();
    Box::new(move |from, to| {
        fs::rename(from, to)?;
        if to == root.join(first) {
            fs::hard_link(to, root.join(alias))?;
        }
        Ok(())
    })
}

#[test]
fn a_second_name_for_a_file_just_created_is_refused_and_rolled_back() {
    let project = TestProject::new();
    project.put("keep.md", "k");
    let before = project.snapshot();
    let rename = aliasing("e1.md", "e2.md", project.project.path());
    let mut adapter = project.adapter().with_rename(rename);

    let changes = vec![write("e1.md", "one"), write("e2.md", "two")];
    let error = adapter.write_all(&plan(changes)).unwrap_err();

    assert_eq!(error, ProjectError::DuplicatePath("e2.md".into()));
    assert!(!project.exists("e1.md"));
    assert_eq!(
        project.snapshot().len(),
        before.len() + 1,
        "only the alias is left"
    );
}
