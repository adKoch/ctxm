//! After the write of an unapply: what is left of the template, and how to finish the files kept
//! with their original. Every name from the history is escaped.

use ctxm_core::history::AppliedTemplate;
use ctxm_core::library::escaped;
use ctxm_core::unapply::UnapplyPlan;

use super::held;
use crate::porcelain::TemplateLeft;

/// What the history still holds of `template` after the plan is written.
pub(in crate::commands::unapply) fn template_left(
    plan: &UnapplyPlan,
    template: &AppliedTemplate,
) -> TemplateLeft {
    let history = plan.history();
    let files = history.map_or(0, |history| {
        let of_template = history.files.iter();
        of_template
            .filter(|file| file.belongs_to(&template.name))
            .count()
    });
    let applied = history.is_some_and(|history| {
        let mut listed = history.templates.iter();
        listed.any(|listed| listed.name == template.name)
    });
    TemplateLeft { files, applied }
}

/// After the write: what is left of the template, then the files kept with their original and
/// how to finish them.
pub(in crate::commands::unapply) fn written(
    plan: &UnapplyPlan,
    template: &AppliedTemplate,
) -> Vec<String> {
    let mut lines = vec![what_is_left(plan, template)];
    let held_files = plan.files().iter().filter(|file| held(file));
    let held_paths: Vec<String> = held_files.map(|file| escaped(&file.path)).collect();
    if !held_paths.is_empty() {
        lines.push(held_line(&held_paths));
        lines.push(FINISH_HINT.to_string());
    }
    lines
}

fn what_is_left(plan: &UnapplyPlan, template: &AppliedTemplate) -> String {
    let name = escaped(&template.name);
    let left = template_left(plan, template);
    if plan.history().is_none() {
        return format!("Unapplied template {name}: nothing of ctxm is left in the project.");
    }
    if !left.applied {
        return format!("Unapplied template {name}: the project no longer uses it.");
    }
    let released = plan.files().iter().filter(|file| !held(file)).count();
    format!(
        "Unapplied {}; template {name} still manages {}.",
        files(released),
        files(left.files)
    )
}

pub(in crate::commands::unapply) fn held_line(paths: &[String]) -> String {
    format!(
        "{} kept with the original in .ctxm/: {}.",
        files(paths.len()),
        paths.join(", ")
    )
}

pub(in crate::commands::unapply) const FINISH_HINT: &str =
    "To finish: `ctxm diff --original <file>` shows the original; `ctxm \
    unapply --take-original <file>` takes it back as it was, or settle the file and run `ctxm \
    unapply <file>`.";

fn files(count: usize) -> String {
    match count {
        1 => "1 file".to_string(),
        count => format!("{count} files"),
    }
}
