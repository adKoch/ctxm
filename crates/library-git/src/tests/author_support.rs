//! Test support for storing authored templates: requests over the fixture library, the plans the
//! core makes of them, and a snapshot of everything a refused save must leave as it was.

use ctxm_core::library::Library;
use std::collections::BTreeMap;
use std::fs;

use ctxm_core::library::{
    plan_new_template, plan_template_edit, AuthorPlan, AuthorRequest, AuthoredEntry, AuthoredFile,
    FragmentSource, WrittenFragment,
};

use super::builder::TestRepository;

pub const RUST: &str = "local/templates/rust/template.toml";
pub const RUST_CLAUDE: &str = "local/fragments/rust/CLAUDE.md";
pub const RUSTFMT: &str = "local/fragments/rust/rustfmt.toml";
pub const HOOK: &str = "local/fragments/rust/hooks/check.sh";

pub fn request(name: &str, entries: Vec<AuthoredEntry>) -> AuthorRequest {
    AuthorRequest {
        name: name.to_string(),
        description: Some(format!("The {name} template")),
        variables: BTreeMap::new(),
        entries,
    }
}

/// An entry for `target` whose content is written at `path` below the template's own folder.
pub fn written(target: &str, path: &str, content: &str, executable: bool) -> AuthoredEntry {
    entry(
        target,
        FragmentSource::Written(WrittenFragment {
            path: path.to_string(),
            bytes: content.as_bytes().to_vec(),
            executable,
        }),
    )
}

pub fn kept(target: &str, fragment: &str) -> AuthoredEntry {
    entry(target, FragmentSource::Kept(fragment.to_string()))
}

fn entry(target: &str, fragment: FragmentSource) -> AuthoredEntry {
    AuthoredEntry::File(AuthoredFile {
        target: target.to_string(),
        merge_type: None,
        render: false,
        fragment,
    })
}

/// A new template `notes` with a Markdown file and an executable hook.
pub fn notes_plan(repository: &TestRepository) -> AuthorPlan {
    let notes = request(
        "notes",
        vec![
            AuthoredEntry::Link("claude-base".to_string()),
            written("NOTES.md", "NOTES.md", "# Notes\n", false),
            written("check.sh", "hooks/check.sh", "#!/bin/sh\nexit 0\n", true),
        ],
    );
    plan_new_template(Library::of(&repository.library()), &notes).expect("a new template plans")
}

/// An edit of `rust`: its `CLAUDE.md` rewritten, `rustfmt.toml` dropped (so removed), an
/// executable hook added, the shared workflow kept.
pub fn rust_edit_plan(repository: &TestRepository) -> AuthorPlan {
    let rust = request(
        "rust",
        vec![
            AuthoredEntry::Link("claude-base".to_string()),
            written("CLAUDE.md", "CLAUDE.md", "# Rust, edited\n", false),
            kept("docs/workflow.md", "claude/workflow.md"),
            written(
                "check.sh",
                "hooks/check.sh",
                "#!/bin/sh\ncargo test\n",
                true,
            ),
        ],
    );
    plan_template_edit(Library::of(&repository.library()), &rust).expect("an edit plans")
}

/// The paths that differ between two commits, sorted; the description tests use it too.
pub fn changed_paths(repository: &TestRepository, from: &str, to: &str) -> Vec<String> {
    let tree = |id: &str| {
        let commit = repository.repository.find_commit(id.parse().unwrap());
        commit.unwrap().tree().unwrap()
    };
    let diff = repository
        .repository
        .diff_tree_to_tree(Some(&tree(from)), Some(&tree(to)), None)
        .unwrap();
    let path = |delta: git2::DiffDelta<'_>| {
        let file = delta.new_file().path().or(delta.old_file().path());
        file.unwrap().display().to_string()
    };
    let mut paths: Vec<String> = diff.deltas().map(path).collect();
    paths.sort();
    paths
}

/// Everything a refused or failed save must leave as it was: `HEAD`, the index entries, the
/// status lines, and each working-tree file with its content.
#[derive(Debug, PartialEq, Eq)]
pub struct Snapshot {
    head: String,
    index: Vec<(String, git2::Oid, u32)>,
    status: Vec<String>,
    files: Vec<(String, Vec<u8>)>,
}

pub fn snapshot(repository: &TestRepository) -> Snapshot {
    let mut index = repository.repository.index().unwrap();
    index.read(true).unwrap();
    let entry = |entry: git2::IndexEntry| {
        let path = String::from_utf8_lossy(&entry.path).into_owned();
        (path, entry.id, entry.mode)
    };
    let read = |path: String| {
        let bytes = fs::read(repository.path().join(&path)).unwrap_or_default();
        (path, bytes)
    };
    Snapshot {
        head: repository.head_id(),
        index: index.iter().map(entry).collect(),
        status: repository.status(),
        files: repository.working_files().into_iter().map(read).collect(),
    }
}
