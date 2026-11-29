//! A project with templates `a` and `b` from an in-memory library: both add a section to the
//! owner's CLAUDE.md; only `b` replaces the owner's rule file and creates a hook in a new folder.

use crate::apply::{ApplyRequest, Applying};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{FileChange, ProjectFiles, WritePlan};
use crate::library::tests::apply_at_commit::plan_applying_in_any_commit;
use crate::library::tests::memory_store::MemoryStore;
use crate::library::{
    AllReleases, Library, LibraryAtCommit, LibraryStore, OpenCommitError, Release, ReleaseStore,
    StoreError,
};
use crate::rendering::ProjectBuiltins;
use crate::unapply::{plan_unapplying, TakeOut, UnapplyError, Unapplying};

pub fn library() -> MemoryStore {
    let a = section("a.md");
    let b = format!(
        "{}{}{}",
        section("b.md"),
        entry("b-rule.md", ".claude/rules/b.md"),
        entry("b-hook.sh", ".claude/hooks/b.sh")
    );
    MemoryStore::default()
        .with_template("a", &a)
        .with_template("b", &b)
        .with_fragment_bytes("a.md", b"# A\n\nFrom a.\n\nMore from a.\n")
        .with_fragment_bytes("b.md", b"# B\n\nFrom b.\n")
        .with_fragment_bytes("b-rule.md", b"Rule of b.\n")
        .with_fragment_bytes("b-hook.sh", b"#!/bin/sh\necho b\n")
}

fn section(fragment: &str) -> String {
    let markdown = "merge-type = \"markdown-merge\"\n";
    format!("{}{markdown}", entry(fragment, "CLAUDE.md"))
}

fn entry(fragment: &str, target: &str) -> String {
    format!("[[entry]]\nfragment = \"{fragment}\"\ntarget = \"{target}\"\n")
}

pub fn builtins() -> ProjectBuiltins {
    ProjectBuiltins {
        name: "demo".to_string(),
        path: "/work/demo".to_string(),
    }
}

/// The owner's CLAUDE.md and rule file with `a` applied.
pub fn with_a() -> MemoryProject {
    let project = MemoryProject::default()
        .with_file("CLAUDE.md", "# Mine\n\nMy notes.\n")
        .with_file(".claude/rules/b.md", "My rule.\n");
    applying(project, "a")
}

/// `with_a`, then `b` added.
pub fn with_a_and_b() -> MemoryProject {
    applying(with_a(), "b")
}

fn applying(mut project: MemoryProject, template: &str) -> MemoryProject {
    let (project_builtins, no_values) = (builtins(), Default::default());
    let request = ApplyRequest {
        template,
        source: "local",
        commit: "c1c1",
        values: &no_values,
        project: &project_builtins,
    };
    let write_plan = match plan_applying_in_any_commit(&library(), &project, &request).unwrap() {
        Applying::First(plan) => plan.write_plan().clone(),
        Applying::Added(plan) => plan.write_plan().clone(),
    };
    project.write_all(&write_plan).unwrap();
    project
}

pub fn plan_out<Adapter: LibraryStore + ReleaseStore>(
    library: &Adapter,
    project: &MemoryProject,
    template: &str,
) -> Result<Unapplying, UnapplyError> {
    let project_builtins = builtins();
    let request = TakeOut {
        template,
        project: &project_builtins,
    };
    plan_unapplying(Library::of(library), project, &request)
}

/// The owner replaces `from` with `to` in `path`.
pub fn edit_text(project: &mut MemoryProject, path: &str, from: &str, to: &str) {
    let edited = project.text(path).unwrap().replace(from, to);
    let change = FileChange::write(path, edited.into_bytes(), false);
    project
        .write_all(&WritePlan::new(vec![change]).unwrap())
        .unwrap();
}

pub fn deleting(path: &str) -> WritePlan {
    WritePlan::new(vec![FileChange::remove(path)]).unwrap()
}

/// A library that must not be read.
pub struct Unreadable;

impl LibraryStore for Unreadable {
    fn read_template(&self, name: &str) -> Result<Option<String>, StoreError> {
        panic!("the library was read for template {name}")
    }

    fn fragment_exists(&self, path: &str) -> Result<bool, StoreError> {
        panic!("the library was read for {path}")
    }

    fn read_fragment(&self, path: &str) -> Result<Option<Vec<u8>>, StoreError> {
        panic!("the library was read for {path}")
    }

    fn is_executable(&self, path: &str) -> Result<bool, StoreError> {
        panic!("the library was read for {path}")
    }

    fn list_fragment_files(&self, directory: &str) -> Result<Vec<String>, StoreError> {
        panic!("the library was read for {directory}")
    }

    fn list_templates(&self) -> Result<Vec<String>, StoreError> {
        panic!("the library was read for its templates")
    }
}

impl ReleaseStore for Unreadable {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        panic!("the library's releases were read for {template}")
    }

    fn list_all_releases(&self) -> Result<AllReleases, StoreError> {
        panic!("the library's releases were read")
    }

    fn open_commit(&self, commit: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError> {
        panic!("the library was opened at {commit}")
    }
}
