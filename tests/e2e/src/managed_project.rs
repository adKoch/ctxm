//! A project with a ctxm history, for the CLI tests of commands that read it. The history is
//! made by the core's `compose_save`, so it has the lock and stored copies an apply leaves.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use ctxm_core::history::{
    compose_save, AppliedFile, AppliedTemplate, BaseCopy, FileAction, History, ManagedFile,
};
use ctxm_core::MergeType;

/// The one template the history names: `rust` from the `local` source at commit `c0ffee1`.
const TEMPLATE: &str = "rust";
const COMMIT: &str = "c0ffee1";

/// Writes into `project` what ctxm leaves when `rust` placed each of `paths` holding `content`
/// (merge type `replace`, no base copy): the files, their rendered copies and the lock.
pub fn write_managed_project(project: &Path, paths: &[&str], content: &[u8]) {
    let plan = compose_save(&history(paths), &applied(paths, content)).expect("a valid history");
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
        commit: COMMIT.to_string(),
    };
    let managed = |path: &&str| ManagedFile {
        path: path.to_string(),
        template: TEMPLATE.to_string(),
        merge_type: MergeType::Replace,
        executable: false,
        has_base: false,
        conflicted: false,
    };
    History {
        templates: vec![template],
        values: BTreeMap::new(),
        files: paths.iter().map(managed).collect(),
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
