//! An update's files as the review shows them (porcelain `change` with its `mark`, `warning` and
//! `conflict` records), and their diff as `ctxm diff --incoming` prints it. A denylisted file is
//! listed, its diff withheld.

use ctxm_core::apply::CodeRisk;
use ctxm_core::library::escaped;
use ctxm_core::status::ChangeSides;
use ctxm_core::update::{UpdateChange, UpdatePlan, UpdatedFile};
use serde::Serialize;

use super::super::text::Label;
use super::super::{refusal, ApiError};
use crate::denylist::is_denied;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewedFile {
    path: Label,
    change: &'static str,
    merge_type: &'static str,
    executable: bool,
    conflicted: bool,
    marks: Vec<&'static str>,
    warnings: Vec<&'static str>,
    withheld: bool,
}

/// The plan's files a request asks for: all, or the one `file=` names.
pub struct Selection<'a>(&'a [UpdatedFile]);

impl<'a> Selection<'a> {
    pub fn of(plan: &'a UpdatePlan, file: Option<&str>) -> Result<Self, ApiError> {
        let files = plan.files();
        let Some(path) = file else {
            return Ok(Self(files));
        };
        match files.iter().position(|planned| planned.path == path) {
            Some(at) => Ok(Self(&files[at..=at])),
            None => Err(refusal::not_listed(format!(
                "`{}` is neither a file ctxm manages in this project nor a target of its template",
                escaped(path)
            ))),
        }
    }

    pub fn files(&self) -> &[UpdatedFile] {
        self.0
    }

    pub fn reviewed(&self) -> Vec<ReviewedFile> {
        self.0.iter().map(reviewed).collect()
    }

    /// What an update with nothing new lists: the files still conflicted, as `ctxm update` does.
    pub fn still_conflicted(&self) -> Vec<ReviewedFile> {
        let conflicted = self.0.iter().filter(|file| file.conflicted);
        conflicted.map(reviewed).collect()
    }
}

/// `none` for a skipped file's merge type, as porcelain prints it. A draft's preview reviews its
/// files alike.
pub fn reviewed(file: &UpdatedFile) -> ReviewedFile {
    ReviewedFile {
        path: Label::of(&file.path),
        change: file.change.name(),
        merge_type: file.merge_type.map_or("none", |kind| kind.name()),
        executable: file.executable,
        conflicted: file.conflicted,
        marks: marked(file).iter().copied().map(CodeRisk::name).collect(),
        warnings: file
            .warnings
            .iter()
            .map(|warning| warning.kind.name())
            .collect(),
        withheld: is_denied(&file.path),
    }
}

/// A created, modified or restored file is marked, as `UpdatePlan::code_running_changes` counts.
fn marked(file: &UpdatedFile) -> &[CodeRisk] {
    if writes(file) {
        &file.risks
    } else {
        &[]
    }
}

/// The diff of every file the update writes or removes, in the plan's order; none of a
/// denylisted file.
pub fn diff_lines(files: &[UpdatedFile]) -> Vec<String> {
    let shown = files
        .iter()
        .filter(|file| writes(file) && !is_denied(&file.path));
    shown.flat_map(file_diff).collect()
}

fn writes(file: &UpdatedFile) -> bool {
    matches!(
        file.change,
        UpdateChange::Create | UpdateChange::Modify | UpdateChange::Drop
    )
}

fn file_diff(file: &UpdatedFile) -> Vec<String> {
    let sides = ChangeSides {
        path: &file.path,
        before: file.before.as_deref(),
        after: file.content.as_deref(),
    };
    sides.diff()
}
