//! Starting a draft from a project (REQ-009 §2a.1): a managed project's draft starts from its
//! templates, so adding to a managed project and starting a new one work the same way.

use crate::history::{load_history, read_own_layer, History, HistoryError, ProjectFiles};
use crate::update::template_names;

use super::model::Draft;

/// A draft of the project as it is: its templates in the order they were added, its values, the
/// commit its templates are pinned to and its own layer (REQ-009 §2a.8: an own part changes
/// through a draft). A project without templates (a new folder) starts at `library_commit`,
/// keeping a lock's values. Nothing is written: the caller stores the draft.
pub fn start_draft(
    project: &dyn ProjectFiles,
    library_commit: &str,
) -> Result<Draft, HistoryError> {
    let history = load_history(project)?.unwrap_or_default();
    let commit = pinned_commit(&history).unwrap_or(library_commit);
    let own = read_own_layer(project, &history)?;
    Ok(Draft {
        templates: template_names(&history),
        commit: commit.to_string(),
        values: history.values,
        own,
    })
}

/// Every plan pins the whole to one commit (ADR-022 §2), so the first template's is the project's.
fn pinned_commit(history: &History) -> Option<&str> {
    let first = history.templates.first();
    first.map(|template| template.commit.as_str())
}
