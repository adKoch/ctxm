//! A project with a ctxm history, for the CLI tests of commands that read it. The history is
//! made by the core's `compose_save`, so it has the lock and stored copies an apply leaves.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use ctxm_core::history::{
    compose_save, AppliedFile, AppliedTemplate, BaseCopy, FileAction, History, ManagedFile,
    TemplatePin,
};
use ctxm_core::MergeType;

/// The one template the history names: `rust` from the `local` source at commit `c0ffee1`.
const TEMPLATE: &str = "rust";
const COMMIT: &str = "c0ffee1";

/// Writes into `project` what ctxm leaves when `rust` placed each of `paths` holding `content`
/// (merge type `replace`, no base copy): the files, their rendered copies and the lock.
pub fn write_managed_project(project: &Path, paths: &[&str], content: &[u8]) {
    write_history(project, &history(paths), &applied(paths, content));
}

/// The files of a history an update left with conflicts.
pub struct ConflictedFiles<'a> {
    /// Every managed file, as `write_managed_project` takes them.
    pub paths: &'a [&'a str],
    /// Those of `paths` the lock records as conflicted.
    pub conflicted: &'a [&'a str],
    /// What each file and its rendered copy hold.
    pub content: &'a [u8],
}

/// `write_managed_project`, with the lock recording `files.conflicted` as conflicted, as an
/// update leaves a file it could not merge. A test writes the conflict markers into the file.
pub fn write_conflicted_project(project: &Path, files: &ConflictedFiles) {
    let mut history = history(files.paths);
    for file in &mut history.files {
        file.conflicted = files.conflicted.contains(&file.path.as_str());
    }
    write_history(project, &history, &applied(files.paths, files.content));
}

fn write_history(project: &Path, history: &History, applied: &[AppliedFile]) {
    let plan = compose_save(history, applied).expect("a valid history");
    for change in plan.changes() {
        if let FileAction::Write { bytes, .. } = &change.action {
            write(&project.join(&change.path), bytes);
        }
    }
}

fn history(paths: &[&str]) -> History {
    let template = AppliedTemplate {
        name: TEMPLATE.to_string(),
        source: "local".to_string(),
        pin: TemplatePin::Commit(COMMIT.to_string()),
    };
    let managed = |path: &&str| ManagedFile {
        path: path.to_string(),
        templates: vec![TEMPLATE.to_string()],
        merge_type: MergeType::Replace,
        executable: false,
        has_base: false,
        base_executable: None,
        conflicted: false,
    };
    History {
        templates: vec![template],
        values: BTreeMap::new(),
        defaults: BTreeMap::new(),
        files: paths.iter().map(managed).collect(),
        folders: Vec::new(),
    }
}

fn applied(paths: &[&str], content: &[u8]) -> Vec<AppliedFile> {
    let file = |path: &&str| AppliedFile {
        path: path.to_string(),
        merged: content.to_vec(),
        base: BaseCopy::None,
        rendered: content.to_vec(),
    };
    paths.iter().map(file).collect()
}

fn write(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().expect("a parent")).expect("folders");
    fs::write(path, bytes).expect("written");
}
