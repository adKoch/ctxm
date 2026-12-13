//! What applying the draft prints, for people or with `--porcelain` for scripts: the review
//! before the question, and the summary after the write. The setup is named with the project's
//! own layer in words (REQ-009 §2a.7); every name from the library is escaped.

use ctxm_core::draft::{Draft, DraftPlan};
use ctxm_core::library::escaped;

use super::super::added::{joined_setup, read_at, setup_named};
use super::super::review::{code_running_count, file_lines};
use super::super::SOURCE;
use super::reviewed::DraftedFile;
use crate::commands::clashes;
use crate::commands::draft::values_shown;
use crate::commands::update::review::conflicts;
use crate::output::Output;
use crate::porcelain;

/// The review: `apply the draft (...)`, the setup, the library's move, the clash warning, every
/// file with its change and marks, the conflicts, how many changes can run code, and
/// `plan <identifier>`.
pub fn lines(plan: &DraftPlan, draft: &Draft, output: &Output) -> Vec<String> {
    if output.is_porcelain() {
        return porcelain::draft_apply_plan(plan, draft);
    }
    let style = output.stdout_style();
    let whole = plan.plan();
    let mut lines = vec![style.bold(&heading(plan))];
    lines.push(joined_setup(whole.history(), &plan.commit));
    lines.extend(values_review(draft));
    lines.extend(library_moved(plan));
    lines.extend(clashes::lines(whole.clashes()));
    let after = whole.history();
    for file in whole.files() {
        lines.extend(file_lines(&DraftedFile { file, after }, style));
    }
    lines.extend(conflicts::to_review(whole).map(|line| style.bold(&line)));
    lines.push(code_running_count(whole.code_running_changes(), style));
    lines.push(format!("plan {}", whole.id()));
    lines
}

/// The draft's values with the `--var` ones joined, when there are any: what the lock will keep.
/// A line of the heading, at its margin: an indented line under a file is that file's note.
fn values_review(draft: &Draft) -> Vec<String> {
    let mut lines = Vec::new();
    if !draft.values.is_empty() {
        lines.push(format!("values: {}", values_shown(&draft.values)));
    }
    for instance in &draft.instances {
        if !instance.values.is_empty() {
            lines.push(format!(
                "values ({}): {}",
                escaped(&instance.label()),
                values_shown(&instance.values)
            ));
        }
    }
    lines
}

/// `apply the draft (commit c2, source local)`, or with the pins when a template is held at
/// another: `apply the draft (coding@2.0, nix (commit c1), source local)`.
fn heading(plan: &DraftPlan) -> String {
    let templates = &plan.plan().history().templates;
    format!(
        "apply the draft ({}, source {SOURCE})",
        read_at(templates, &plan.commit)
    )
}

/// REQ-009 §2a.2: a draft made at an older commit is planned at the current one for a template
/// without a pin, and says so.
fn library_moved(plan: &DraftPlan) -> Option<String> {
    plan.library_changed().then(|| {
        format!(
            "The library changed since the draft was made at commit {}: planned at commit {}.",
            escaped(&plan.draft_commit),
            escaped(&plan.commit)
        )
    })
}

/// After the write: what the project's setup is now, then the files left conflicted. Scripts get
/// an `applied` record per template, as `status` lists them.
pub fn written(plan: &DraftPlan, output: &Output) -> Vec<String> {
    let history = plan.plan().history();
    if output.is_porcelain() {
        return history.templates.iter().map(porcelain::applied).collect();
    }
    let managed = history.files.len();
    let files = if managed == 1 { "file" } else { "files" };
    let mut lines = vec![format!(
        "Applied the draft at {}: {}; {managed} managed {files}.",
        read_at(&history.templates, &plan.commit),
        setup_named(history)
    )];
    lines.extend(conflicts::to_resolve(plan.plan()));
    lines
}
