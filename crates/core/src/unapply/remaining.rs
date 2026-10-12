//! The history an unapply leaves: the released files go; an unapplied template goes too unless a
//! file of it is held; with no template left, nothing of the history stays (ADR-004).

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
    let mut history = before.clone();
    history
        .files
        .retain(|file| !gone.contains(file.path.as_str()));
    if let UnapplyRequest::Template(name) = request {
        remove_template_without_files(&mut history, name);
    }
    (!history.templates.is_empty()).then_some(history)
}

/// A held file still names its template, which therefore stays listed.
fn remove_template_without_files(history: &mut History, name: &str) {
    if !history.files.iter().any(|file| file.template == name) {
        history.templates.retain(|template| template.name != name);
    }
}
