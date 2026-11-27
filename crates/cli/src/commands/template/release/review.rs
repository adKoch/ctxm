//! What `template release` prints: the review the owner reads before the question (the release,
//! the latest version it follows, one line per file it changes with apply's `!! CAN RUN CODE`
//! mark under each that can run code, how many can, the plan's identifier) and the release once
//! stored. For scripts the same plan gives the `release`, `release-file`, `mark` and `released`
//! records (`crate::porcelain`), so the two cannot disagree. Every name is escaped.

use ctxm_core::library::{escaped, NewRelease, Release, ReleasePlan, ReviewedFile, TemplateFile};

use crate::commands::apply::review::{code_mark, code_running_count, dry_run_hint};
use crate::error::CliError;
use crate::output::Output;
use crate::porcelain::{self, file_path, released_mode, FileMode};
use crate::style::Style;

/// The review, as records or for people.
pub fn print(plan: &ReleasePlan, output: &Output) -> Result<(), CliError> {
    let lines = if output.is_porcelain() {
        records(plan)
    } else {
        lines(plan, output.stdout_style())
    };
    lines.iter().try_for_each(|line| output.line(line))
}

/// After the review of a dry run: how to release exactly this plan (for people only).
pub fn print_dry_run(plan: &ReleasePlan, output: &Output) -> Result<(), CliError> {
    if output.is_porcelain() {
        return Ok(());
    }
    output.line(&dry_run_hint(plan.id()))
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

/// The file's `!! CAN RUN CODE: <reasons>` line, as apply's review words it; none when it
/// cannot run code. The `d` diff prints it above the file's diff too.
pub fn file_mark(file: &ReviewedFile, style: Style) -> Option<String> {
    code_mark(&file.risks(), style)
}

fn records(plan: &ReleasePlan) -> Vec<String> {
    let mut records = vec![porcelain::release(plan)];
    records.extend(plan.review().iter().flat_map(porcelain::release_file));
    records
}

fn lines(plan: &ReleasePlan, style: Style) -> Vec<String> {
    let mut lines = vec![heading(plan)];
    for file in plan.review() {
        lines.push(file_line(file));
        lines.extend(file_mark(file, style));
    }
    lines.push(code_running_count(plan.code_running_changes(), style));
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
    let mode = match released_mode(file) {
        FileMode::Plain => "",
        FileMode::Executable => " (EXECUTABLE)",
        FileMode::Cleared => " (EXECUTABLE BIT REMOVED)",
    };
    format!("{change:<10} {shown}{mode}")
}
