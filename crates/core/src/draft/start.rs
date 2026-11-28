//! Starting a draft from a project (REQ-009 §2a.1): a managed project's draft starts from its
//! templates, so adding to a managed project and starting a new one work the same way.

use std::collections::BTreeMap;

use crate::history::{
    load_history, read_own_layer, History, HistoryError, ProjectFiles, TemplatePin,
};
use crate::update::template_names;

use super::model::Draft;

/// A draft of the project as it is: its templates in the order they were added, each at the pin
/// it has, its values and its own layer (REQ-009 §2a.8: an own part changes through a draft),
/// made at `library_commit`, the commit the library is open at, whatever its templates are
/// pinned to. A project without templates (a new folder) keeps a lock's values. Nothing is
/// written: the caller stores the draft.
pub fn start_draft(
    project: &dyn ProjectFiles,
    library_commit: &str,
) -> Result<Draft, HistoryError> {
    let history = load_history(project)?.unwrap_or_default();
    let own = read_own_layer(project, &history)?;
    Ok(Draft {
        templates: template_names(&history),
        pins: pins_of(&history),
        commit: library_commit.to_string(),
        values: history.values,
        own,
    })
}

/// Applying a draft never moves a template the owner pinned: only `ctxm update` moves pins.
fn pins_of(history: &History) -> BTreeMap<String, TemplatePin> {
    let pins = history.templates.iter();
    pins.map(|template| (template.name.clone(), template.pin.clone()))
        .collect()
}
