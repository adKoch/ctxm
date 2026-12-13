//! Starting a draft from a project (REQ-009 §2a.1, REQ-014 §3): a managed project's draft starts
//! from its applied instances (presets, pins, and scoped values included), so adding to a managed
//! project and starting a new one work the same way.

use crate::history::{load_history, read_own_layer, History, HistoryError, ProjectFiles};

use super::model::{Draft, DraftInstance};

/// A draft of the project as it is: its template instances in the order they were added (each with
/// its presets, pin, and scoped values), its project-wide values and its own layer (REQ-009 §2a.8),
/// made at `library_commit`. A project without templates (a new folder) keeps a lock's values.
/// Nothing is written: the caller stores the draft.
pub fn start_draft(
    project: &dyn ProjectFiles,
    library_commit: &str,
) -> Result<Draft, HistoryError> {
    let history = load_history(project)?.unwrap_or_default();
    let own = read_own_layer(project, &history)?;
    Ok(Draft {
        instances: instances_of(&history),
        commit: library_commit.to_string(),
        values: history.values,
        own,
    })
}

/// Applying a draft never moves a template the owner pinned: only `ctxm update` moves pins.
fn instances_of(history: &History) -> Vec<DraftInstance> {
    history
        .templates
        .iter()
        .map(|template| DraftInstance {
            name: template.name.clone(),
            presets: template.presets.clone(),
            pin: Some(template.pin.clone()),
            values: template.values.clone(),
        })
        .collect()
}
