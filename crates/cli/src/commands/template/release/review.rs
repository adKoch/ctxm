//! What `template release` prints: the review the owner reads before the question (the release,
//! the latest version it follows, one line per file it changes, the plan's identifier) and the
//! release once stored. For scripts the same plan gives the `release`, `release-file` and
//! `released` records (`crate::porcelain`), so the two cannot disagree. Every name is escaped.

use ctxm_core::library::{escaped, NewRelease, Release, ReleasePlan, ReviewedFile, TemplateFile};

use crate::commands::apply::review::dry_run_hint;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain::{self, file_path, FileMode};

/// The review, as records or for people.
pub fn print(plan: &ReleasePlan, output: &Output) -> Result<(), CliError> {
    let lines = if output.is_porcelain() {
        records(plan)
    } else {
        lines(plan)
    };
    lines.iter().try_for_each(|line| output.line(line))
}

/// After the review of a dry run: how to release exactly this plan (for people only).
pub fn print_dry_run(plan: &ReleasePlan, output: &Output) -> Result<ExitStatus, CliError> {
    if !output.is_porcelain() {
        output.line(&dry_run_hint(plan.id()))?;
    }
    Ok(ExitStatus::Ok)
}

/// `Released coding@3.0 at commit <c>.`, or the `released` record.
pub fn print_released(
    planned: &NewRelease,
    stored: &Release,
    output: &Output,
) -> Result<(), CliError> {
    if output.is_porcelain() {
        return output.line(&porcelain::released(planned, stored));
    }
    output.line(&format!(
        "Released {}@{} at commit {}.",
        escaped(planned.template.as_str()),
        stored.version,
        escaped(&stored.commit)
    ))
}

fn records(plan: &ReleasePlan) -> Vec<String> {
    let mut records = vec![porcelain::release(plan)];
    records.extend(plan.review().iter().map(porcelain::release_file));
    records
}

fn lines(plan: &ReleasePlan) -> Vec<String> {
    let mut lines = vec![heading(plan)];
    lines.extend(plan.review().iter().map(file_line));
    lines.push(format!("plan {}", plan.id()));
    lines
}

/// `release template coding at 3.0 (since coding@2.0)`, or `(first release: every file)`.
fn heading(plan: &ReleasePlan) -> String {
    let planned = plan.release();
    let template = escaped(planned.template.as_str());
    let since = match plan.since() {
        Some(latest) => format!("since {template}@{}", latest.version),
        None => "first release: every file".to_string(),
    };
    format!(
        "release template {template} at {} ({since})",
        planned.version
    )
}

/// `modify     template.toml`, `create     fragment coding/run.sh (EXECUTABLE)`.
fn file_line(file: &ReviewedFile) -> String {
    let change = file.change().name();
    let shown = match &file.file {
        TemplateFile::Manifest => escaped(file_path(&file.file)),
        TemplateFile::Fragment(path) => format!("fragment {}", escaped(path)),
    };
    let mode = match FileMode::of(file) {
        FileMode::Plain => "",
        FileMode::Executable => " (EXECUTABLE)",
        FileMode::Cleared => " (EXECUTABLE BIT REMOVED)",
    };
    format!("{change:<10} {shown}{mode}")
}
