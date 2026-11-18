//! After the write of an unapply: what is left of the templates, and how to finish the files
//! kept with their original. Every name from the history is escaped.

use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::library::escaped;

use crate::commands::update::review::templates_named;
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

/// After the write: what is left of the templates, then the files kept with their original and
/// how to finish them.
pub(in crate::commands::unapply) fn written(
    plan: &UnapplyPlan,
    templates: &[AppliedTemplate],
) -> Vec<String> {
    let mut lines = vec![what_is_left(plan, templates)];
    let held_files = plan.files().iter().filter(|file| held(file));
    let held_paths: Vec<String> = held_files.map(|file| escaped(&file.path)).collect();
    if !held_paths.is_empty() {
        lines.push(held_line(&held_paths));
        lines.push(FINISH_HINT.to_string());
    }
    lines
}

fn what_is_left(plan: &UnapplyPlan, templates: &[AppliedTemplate]) -> String {
    let named = templates_named(templates);
    let Some(history) = plan.history() else {
        return format!("Unapplied {named}: nothing of ctxm is left in the project.");
    };
    let listed = still_listed(plan, templates);
    if listed.is_empty() {
        let pronoun = if templates.len() == 1 { "it" } else { "them" };
        return format!("Unapplied {named}: the project no longer uses {pronoun}.");
    }
    let released = plan.files().iter().filter(|file| !held(file)).count();
    format!(
        "Unapplied {}; {}.",
        files(released),
        still_managing(history, &listed)
    )
}

/// The templates a held file keeps listed.
fn still_listed(plan: &UnapplyPlan, templates: &[AppliedTemplate]) -> Vec<AppliedTemplate> {
    let listed = templates.iter().filter(|t| template_left(plan, t).applied);
    listed.cloned().collect()
}

/// `template rust still manages 2 files`: the files of `listed` left in `history`.
fn still_managing(history: &History, listed: &[AppliedTemplate]) -> String {
    let managed = history.files.iter();
    let of_listed = managed.filter(|file| listed.iter().any(|t| file.belongs_to(&t.name)));
    let verb = match listed {
        [_] => "manages",
        _ => "manage",
    };
    format!(
        "{} still {verb} {}",
        templates_named(listed),
        files(of_listed.count())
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
