//! Starting a draft from a project (REQ-009 §2a.1): a managed project's draft starts from its
//! templates, so adding to a managed project and starting a new one work the same way.

use std::collections::BTreeMap;

use crate::history::{
    load_history, read_own_layer, History, HistoryError, ProjectFiles, TemplatePin,
};
use crate::update::template_names;

use super::model::Draft;

/// A draft of the project as it is: its templates in the order they were added, the version each
/// is released at, its values, the commit its templates are pinned to and its own layer (REQ-009
/// §2a.8: an own part changes through a draft). A project without templates (a new folder)
/// starts at `library_commit`, keeping a lock's values. Nothing is written: the caller stores
/// the draft.
pub fn start_draft(
    project: &dyn ProjectFiles,
    library_commit: &str,
) -> Result<Draft, HistoryError> {
    let history = load_history(project)?.unwrap_or_default();
    let commit = pinned_commit(&history).unwrap_or(library_commit);
    let own = read_own_layer(project, &history)?;
    Ok(Draft {
        templates: template_names(&history),
        pins: version_pins(&history),
        commit: commit.to_string(),
        values: history.values,
        own,
    })
}

/// A version never moves, so a draft keeps it; a template at a commit follows the library, as
/// `ctxm update` moves it, and the draft says so when the library changed (`DraftPreview`).
fn version_pins(history: &History) -> BTreeMap<String, TemplatePin> {
    let versions = history
        .templates
        .iter()
        .filter(|template| template.pin.version().is_some());
    versions
        .map(|template| (template.name.clone(), template.pin.clone()))
        .collect()
}

/// The first template's commit: a project recorded by one commit has the same for every template.
fn pinned_commit(history: &History) -> Option<&str> {
    let first = history.templates.first();
    first.map(|template| template.pin.commit())
}
