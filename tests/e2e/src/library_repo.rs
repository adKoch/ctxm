//! A throwaway git repository that plays the user's library, built with `git2` only (never the `git` binary).

use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use ctxm_library_git::GitLibrary;
use git2::{IndexAddOption, Repository, Signature, StatusOptions, Time};
use tempfile::TempDir;

/// The library's folder of templates, as a repository path.
pub const TEMPLATES_FOLDER: &str = "local/templates";

/// The library's folder of fragments, as a repository path.
pub const FRAGMENTS_FOLDER: &str = "local/fragments";

/// Where the library keeps a template's files, as a repository path.
pub fn template_folder(template: &str) -> String {
    format!("{TEMPLATES_FOLDER}/{template}")
}

/// Where the library keeps a template's `template.toml`, as a repository path.
pub fn manifest_path(template: &str) -> String {
    format!("{}/template.toml", template_folder(template))
}

/// Where the library keeps a fragment, `path` taken from the fragments folder, as a repository
/// path.
pub fn fragment_path(path: &str) -> String {
    format!("{FRAGMENTS_FOLDER}/{path}")
}

/// The second `signing_at_a_fixed_second` signs every commit at: in 2023, before any run, so a
/// commit the clock signs later in a test is newer, as it would be.
pub const FIXED_SECOND: i64 = 1_700_000_000;

pub struct LibraryRepo {
    directory: TempDir,
    repository: Repository,
    fixed_second: Option<i64>,
}

impl LibraryRepo {
    pub fn init() -> Self {
        let directory = tempfile::tempdir().expect("temp dir");
        let repository = Repository::init(directory.path()).expect("init");
        let mut config = repository.config().expect("config");
        config.set_str("user.name", "Library Owner").expect("name");
        config
            .set_str("user.email", "owner@example.test")
            .expect("email");
        Self {
            directory,
            repository,
            fixed_second: None,
        }
    }

    /// This library with `commit_all` signing at `FIXED_SECOND`, so the same files, message and
    /// parent give the same id on every run: for a fixture whose head a test abbreviates.
    pub fn signing_at_a_fixed_second(mut self) -> Self {
        self.fixed_second = Some(FIXED_SECOND);
        self
    }

    pub fn path(&self) -> &Path {
        self.directory.path()
    }

    pub fn repository(&self) -> &Repository {
        &self.repository
    }

    /// The library's own user, as `init` names it, signing at that second.
    pub fn signature_at(&self, seconds: i64) -> Signature<'static> {
        let owner = self.repository.signature().expect("the library's user");
        let (name, email) = (
            owner.name().expect("a name"),
            owner.email().expect("an email"),
        );
        Signature::new(name, email, &Time::new(seconds, 0)).expect("a signature")
    }

    pub fn write(&self, relative: &str, bytes: &[u8]) {
        let target = self.path().join(relative);
        fs::create_dir_all(target.parent().expect("parent")).expect("mkdir");
        fs::write(target, bytes).expect("write");
    }

    pub fn write_executable(&self, relative: &str, bytes: &[u8]) {
        self.write(relative, bytes);
        let target = self.path().join(relative);
        fs::set_permissions(target, fs::Permissions::from_mode(0o755)).expect("chmod");
    }

    pub fn symlink(&self, relative: &str, points_to: &str) {
        let target = self.path().join(relative);
        fs::create_dir_all(target.parent().expect("parent")).expect("mkdir");
        symlink(points_to, target).expect("symlink");
    }

    pub fn remove(&self, relative: &str) {
        fs::remove_file(self.path().join(relative)).expect("remove");
    }

    /// Stages the whole working tree and commits it on the current branch, signed at the fixed
    /// second if the library has one, else at the clock's; returns the commit id.
    pub fn commit_all(&self, message: &str) -> String {
        let mut index = self.repository.index().expect("index");
        index
            .add_all(["*"], IndexAddOption::DEFAULT, None)
            .expect("add");
        index.update_all(["*"], None).expect("update");
        index.write().expect("write index");
        let tree = self
            .repository
            .find_tree(index.write_tree().expect("tree"))
            .expect("find");
        let signature = self.signature_at(self.fixed_second.unwrap_or_else(seconds_now));
        let parents: Vec<_> = self.head_commit().into_iter().collect();
        let parent_refs: Vec<_> = parents.iter().collect();
        let id = self
            .repository
            .commit(
                Some("HEAD"),
                &signature,
                &signature,
                message,
                &tree,
                &parent_refs,
            )
            .expect("commit");
        id.to_string()
    }

    pub fn stage(&self, relative: &str) {
        let mut index = self.repository.index().expect("index");
        index.add_path(Path::new(relative)).expect("stage");
        index.write().expect("write index");
    }

    pub fn head(&self) -> String {
        self.head_commit().expect("a commit").id().to_string()
    }

    pub fn commit_count(&self) -> usize {
        let mut walk = self.repository.revwalk().expect("walk");
        walk.push_head().expect("head");
        walk.count()
    }

    pub fn open(&self) -> GitLibrary {
        GitLibrary::open(self.path()).expect("opens")
    }

    pub fn open_at(&self, commit: &str) -> GitLibrary {
        GitLibrary::open_at(self.path(), commit).expect("opens at the commit")
    }

    /// Every path git reports (untracked files inside new folders included) with its status.
    pub fn status_lines(&self) -> Vec<String> {
        let mut options = StatusOptions::new();
        options.include_untracked(true).recurse_untracked_dirs(true);
        let statuses = self
            .repository
            .statuses(Some(&mut options))
            .expect("statuses");
        let mut lines: Vec<_> = statuses
            .iter()
            .map(|entry| format!("{:?} {}", entry.status(), entry.path().unwrap_or("?")))
            .collect();
        lines.sort();
        lines
    }

    /// Every file and symlink of the working tree outside `.git`, sorted.
    pub fn working_tree_files(&self) -> Vec<PathBuf> {
        let mut found = Vec::new();
        collect(self.path(), Path::new(""), &mut found);
        found.sort();
        found
    }

    fn head_commit(&self) -> Option<git2::Commit<'_>> {
        self.repository.head().ok()?.peel_to_commit().ok()
    }
}

fn collect(root: &Path, relative: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(root.join(relative)).expect("read dir") {
        let entry = entry.expect("entry");
        let name = relative.join(entry.file_name());
        if name == Path::new(".git") {
            continue;
        }
        if entry.file_type().expect("type").is_dir() {
            collect(root, &name, found);
        } else {
            found.push(name);
        }
    }
}

/// The clock's second, as `git commit` signs with it.
fn seconds_now() -> i64 {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a clock after 1970");
    i64::try_from(since_epoch.as_secs()).expect("a second that fits")
}
