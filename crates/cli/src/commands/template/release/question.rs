//! `Release <name>@<version>? [y/N/d=show diff]` (ADR-014 §3, `.claude/rules/cli.md` 9): the
//! apply's question (`commands/apply/question.rs`) with the release's words and diff. `d` prints
//! the release's diff and asks again.

use ctxm_core::library::{escaped, NewRelease, ReleasePlan, ReviewedFile};
use ctxm_core::status::ChangeSides;

use super::review;
use crate::commands::apply::question::asked;
use crate::error::CliError;
use crate::output::Output;
use crate::porcelain::file_path;
use crate::style::Style;

/// Whether the owner agreed to the release.
pub fn confirmed(plan: &ReleasePlan, output: &Output) -> Result<bool, CliError> {
    asked(&question_for(plan.release()), || print_diff(plan, output))
}

fn question_for(release: &NewRelease) -> String {
    format!(
        "Release {}@{}? [y/N/d=show diff] ",
        escaped(release.template.as_str()),
        release.version
    )
}

/// Every reviewed file's diff, in the review's order, from the latest version (`a/`, or
/// `/dev/null` for a created file) to the release (`b/`, or `/dev/null` for a removed one), each
/// under its `!! CAN RUN CODE` mark.
fn print_diff(plan: &ReleasePlan, output: &Output) -> Result<(), CliError> {
    let style = output.stdout_style();
    plan.review()
        .iter()
        .flat_map(|file| marked_diff(file, style))
        .try_for_each(|line| output.line(&line))
}

/// The file's mark, then the core's diff of its content. A file whose executable mark alone
/// changes has no diff, and no mark here: the review's line shows both.
fn marked_diff(file: &ReviewedFile, style: Style) -> Vec<String> {
    let diff = ChangeSides {
        path: file_path(&file.file),
        before: file.before.as_ref().map(|state| state.bytes.as_slice()),
        after: file.after.as_ref().map(|state| state.bytes.as_slice()),
    }
    .diff();
    if diff.is_empty() {
        return diff;
    }
    review::file_mark(file, style)
        .into_iter()
        .chain(diff)
        .collect()
}
