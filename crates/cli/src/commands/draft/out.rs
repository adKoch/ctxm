//! `ctxm draft show --out <dir>`: every resulting file, as the preview has it, written into a
//! folder outside the project (REQ-009 §2.4). The folder must be new or empty, so nothing of the
//! user's is overwritten; the files go through the project adapter, all or nothing and never
//! through a symbolic link. Its summary (or `draft-out` record) is followed by the plan's clash
//! warning (or `clash` records), as `draft show` gives it.

use std::fs;
use std::iter::once;
use std::path::{Path, PathBuf};

use ctxm_core::draft::DraftPreview;
use ctxm_core::history::{FileChange, ProjectFiles, WritePlan};
use ctxm_core::library::PlanClashes;
use ctxm_project_fs::ProjectDir;

use super::printed::print;
use super::{failed, refused};
use crate::commands::clashes;
use crate::error::{shown, CliError};
use crate::output::Output;
use crate::porcelain;

pub fn write(preview: &DraftPreview, folder: &Path, output: &Output) -> Result<(), CliError> {
    let project = current_folder()?;
    let folder = project.join(folder);
    check_outside(&folder, &project)?;
    check_new_or_empty(&folder)?;
    let plan = result_plan(preview)?;
    fs::create_dir_all(&folder).map_err(|error| CliError::io("create", &folder, &error))?;
    ProjectDir::new(&folder).write_all(&plan).map_err(failed)?;
    clashes::note_unread(&preview.clashes, output);
    let files = plan.changes().len();
    let lines = match output.is_porcelain() {
        true => records(&folder, files, &preview.clashes),
        false => summary(&folder, files, &preview.clashes),
    };
    print(&lines, output)
}

fn current_folder() -> Result<PathBuf, CliError> {
    std::env::current_dir()
        .map_err(|error| CliError::Failed(format!("cannot find the project folder: {error}")))
}

/// Refuses a folder inside the project (or the project itself), where the result would mix with
/// the project's files. Symbolic links are resolved as far as the folder exists; below that, a
/// `..` could lead anywhere, so it is refused.
fn check_outside(folder: &Path, project: &Path) -> Result<(), CliError> {
    let (existing, rest) = existing_part(folder);
    if !existing.exists() {
        return Err(refused(format!(
            "{} has `..` below its existing folders",
            shown(folder)
        )));
    }
    let real = |path: &Path| fs::canonicalize(path).map_err(|e| CliError::io("read", path, &e));
    if real(&existing)?.join(rest).starts_with(real(project)?) {
        return Err(refused(format!(
            "{} is inside the project; --out writes only outside it",
            shown(folder)
        )));
    }
    Ok(())
}

/// The longest leading part of `folder` that exists, and the parts below it; stops at a `..`,
/// whose folder does not exist then.
pub(super) fn existing_part(folder: &Path) -> (PathBuf, PathBuf) {
    let mut existing = folder.to_path_buf();
    let mut rest = Vec::new();
    while !existing.exists() {
        let Some(name) = existing.file_name().map(ToOwned::to_owned) else {
            break;
        };
        rest.push(name);
        existing.pop();
    }
    (existing, rest.iter().rev().collect())
}

/// Refuses a folder that holds anything, or a file at its place.
fn check_new_or_empty(folder: &Path) -> Result<(), CliError> {
    if !folder.exists() {
        return Ok(());
    }
    if !folder.is_dir() {
        return Err(refused(format!("{} is not a folder", shown(folder))));
    }
    let entries = fs::read_dir(folder).map_err(|error| CliError::io("read", folder, &error))?;
    if entries.count() > 0 {
        return Err(refused(format!(
            "{} is not empty; --out writes only into a new or empty folder",
            shown(folder)
        )));
    }
    Ok(())
}

/// Every file present after applying the draft, with its content and executable flag.
fn result_plan(preview: &DraftPreview) -> Result<WritePlan, CliError> {
    let present = preview.files.iter().map(|file| &file.file);
    let changes = present.filter_map(|file| {
        let content = file.content.clone()?;
        Some(FileChange::write(&file.path, content, file.executable))
    });
    WritePlan::new(changes.collect()).map_err(failed)
}

/// The `draft-out` record, then the plan's `clash` records.
fn records(folder: &Path, files: usize, clashes: &PlanClashes) -> Vec<String> {
    let record = porcelain::draft_out(&folder.to_string_lossy(), files);
    once(record)
        .chain(porcelain::plan_clashes(clashes))
        .collect()
}

/// The summary, then the plan's clash warning.
fn summary(folder: &Path, files: usize, clashes: &PlanClashes) -> Vec<String> {
    let summary = format!(
        "Wrote {files} files of the draft's result to {}; the project is unchanged.",
        shown(folder)
    );
    once(summary).chain(clashes::lines(clashes)).collect()
}
