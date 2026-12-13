//! The history an unapply leaves: the released files go; a template goes too once none of its
//! files is left, whatever the request (TSK-036: removing a template's last file removes the
//! template, so the project is no longer a target of its updates); a held file keeps it listed.
//! With no template left, nothing of the history stays (ADR-004).

use std::collections::BTreeSet;

use crate::history::{freed_folders, AppliedTemplate, History, ReleasedFile};
use crate::library::OWN_LAYER;

use super::UnapplyRequest;

/// `None` when no template is left, so the lock and the project values go too.
pub(super) fn history_after(
    before: &History,
    request: UnapplyRequest,
    released: &[ReleasedFile],
) -> Option<History> {
    let gone: BTreeSet<&str> = released.iter().map(|file| file.path.as_str()).collect();
    let touched = touched_templates(before, request, &gone);
    let mut history = before.clone();
    history
        .files
        .retain(|file| !gone.contains(file.path.as_str()));
    for name in touched {
        remove_template_without_files(&mut history, &name);
    }
    drop_defaults_without_own_parts(&mut history);
    (!history.templates.is_empty()).then_some(history)
}

/// The templates the unapply may have emptied: the requested ones, and those of released files.
fn touched_templates(
    before: &History,
    request: UnapplyRequest,
    gone: &BTreeSet<&str>,
) -> BTreeSet<String> {
    let released = before
        .files
        .iter()
        .filter(|file| gone.contains(file.path.as_str()));
    let mut names: BTreeSet<String> = released.flat_map(|file| file.templates.clone()).collect();
    names.extend(requested_templates(before, request));
    names
}

/// The template instance labels the request takes out as a whole: none for a file.
fn requested_templates(before: &History, request: UnapplyRequest) -> Vec<String> {
    match request {
        UnapplyRequest::Template(name) => vec![name.to_string()],
        UnapplyRequest::Instance(instance) => vec![instance.label()],
        UnapplyRequest::Everything => before
            .templates
            .iter()
            .map(AppliedTemplate::label)
            .collect(),
        UnapplyRequest::File(_) | UnapplyRequest::TakeOriginal(_) => Vec::new(),
    }
}

/// The kept template defaults are for rendered own parts (`History::defaults`): with no own-layer
/// file left, they are cleared.
fn drop_defaults_without_own_parts(history: &mut History) {
    if !history.files.iter().any(|file| file.belongs_to(OWN_LAYER)) {
        history.defaults.clear();
    }
}

/// A held file still names its template instance, which therefore stays listed.
fn remove_template_without_files(history: &mut History, label: &str) {
    if !history.files.iter().any(|file| file.belongs_to(label)) {
        history
            .templates
            .retain(|template| template.label() != label);
    }
}

/// The history after a template is taken out of several (`update::plan_taken_out`) or a draft
/// applied ends as an unapply's: a template a file still names stays listed (neither holds a file
/// of the template it leaves out: each is released, REQ-009 §6.2, TSK-171), and the recorded
/// folders no managed file is left in are removed when empty. Returns those folders.
pub(crate) fn finish_taken_out(before: &History, history: &mut History) -> Vec<String> {
    history.templates = still_named(before, history);
    let recorded = History {
        folders: history.folders.clone(),
        ..History::default()
    };
    freed_folders(&recorded, Some(history))
}

/// The templates of `history`, and those of `before` a file of `history` still names, in
/// `before`'s order.
fn still_named(before: &History, history: &History) -> Vec<AppliedTemplate> {
    let listed = |label: &str| {
        history
            .templates
            .iter()
            .find(|template| template.label() == label)
    };
    let named = |label: &str| history.files.iter().any(|file| file.belongs_to(label));
    let kept = before.templates.iter().filter_map(|template| {
        let label = template.label();
        listed(&label).or_else(|| named(&label).then_some(template))
    });
    kept.cloned().collect()
}
