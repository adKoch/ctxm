//! Test support: looking at what a throwaway library repository holds, to check what a write left.

use std::fs;
use std::path::Path;

use super::builder::TestRepository;

impl TestRepository {
    /// The text of a working-tree file.
    pub fn read(&self, path: &str) -> String {
        fs::read_to_string(self.path().join(path)).expect("read file")
    }

    /// Stages one working-tree file without committing.
    pub fn stage(&self, path: &str) {
        let mut index = self.repository.index().expect("index");
        index.add_path(Path::new(path)).expect("stage file");
        index.write().expect("write index");
    }

    pub fn head_id(&self) -> String {
        self.head_commit().expect("head").id().to_string()
    }

    /// Every reference with what it names, `HEAD` included, sorted by name: a commit's or tag
    /// object's id, or the reference a symbolic one follows.
    pub fn references(&self) -> Vec<(String, String)> {
        let named = |reference: git2::Reference<'_>| {
            let name = reference.name().unwrap_or("?").to_string();
            let target = reference.target().map(|id| id.to_string());
            let follows = reference.symbolic_target().map(str::to_string);
            (name, target.or(follows).unwrap_or_default())
        };
        let head = self.repository.find_reference("HEAD").expect("HEAD");
        let others = self.repository.references().expect("references");
        let others = others.map(|reference| named(reference.expect("a reference")));
        let mut all: Vec<_> = std::iter::once(named(head)).chain(others).collect();
        all.sort();
        all
    }

    /// The number of commits reachable from `HEAD`.
    pub fn commit_count(&self) -> usize {
        let mut walk = self.repository.revwalk().expect("revwalk");
        walk.push_head().expect("push head");
        walk.count()
    }

    /// One line per path git reports (`path Status`), untracked files included.
    pub fn status(&self) -> Vec<String> {
        let mut options = git2::StatusOptions::new();
        options.include_untracked(true).recurse_untracked_dirs(true);
        let statuses = self
            .repository
            .statuses(Some(&mut options))
            .expect("status");
        let line = |entry: git2::StatusEntry<'_>| {
            format!("{} {:?}", entry.path().unwrap_or("?"), entry.status())
        };
        statuses.iter().map(line).collect()
    }

    /// Every path in the working tree outside `.git`, sorted.
    pub fn working_files(&self) -> Vec<String> {
        let mut found = Vec::new();
        list_files(self.path(), self.path(), &mut found);
        found.sort();
        found
    }

    /// The commit's parent ids and message.
    pub fn commit_details(&self, id: &str) -> (Vec<String>, String) {
        let commit = self
            .repository
            .find_commit(id.parse().expect("id"))
            .expect("commit");
        let parents = commit
            .parent_ids()
            .map(|parent| parent.to_string())
            .collect();
        (parents, commit.message().unwrap_or_default().to_string())
    }
}

fn list_files(root: &Path, folder: &Path, found: &mut Vec<String>) {
    for entry in fs::read_dir(folder).expect("read folder") {
        let path = entry.expect("entry").path();
        let relative = path.strip_prefix(root).expect("inside root");
        if relative.starts_with(".git") {
            continue;
        }
        if path.is_dir() && !path.is_symlink() {
            list_files(root, &path, found);
        } else {
            found.push(relative.to_string_lossy().to_string());
        }
    }
}
