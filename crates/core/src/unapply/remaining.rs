//! The history an unapply leaves: the released files go; a template goes too once none of its
//! files is left, whatever the request (TSK-036: removing a template's last file removes the
//! template, so the project is no longer a target of its updates); a held file keeps it listed.
//! With no template left, nothing of the history stays (ADR-004).

use std::collections::BTreeSet;

use crate::history::{History, ReleasedFile};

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
    (!history.templates.is_empty()).then_some(history)
}

/// The templates the unapply may have emptied: the requested one, and those of released files.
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
    if let UnapplyRequest::Template(name) = request {
        names.insert(name.to_string());
    }
    names
}

/// A held file still names its template, which therefore stays listed.
fn remove_template_without_files(history: &mut History, name: &str) {
    if !history.files.iter().any(|file| file.belongs_to(name)) {
        history.templates.retain(|template| template.name != name);
    }
}
