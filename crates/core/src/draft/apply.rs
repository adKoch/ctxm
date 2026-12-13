//! Applying a draft (REQ-009 §2.6, §2a.2–2a.3, §2a.8; ADR-022 §2, §4): the plan that makes the
//! draft the project's setup, with its templates in their order, its values (only its: the draft
//! is the whole setup) and its own layer, stored in `.ctxm/own/` and marked in the lock. A
//! template or own fragment the draft left out is given back as `unapply --template` gives it
//! back, and the draft is removed. The preview is this plan's files, so applying writes byte for
//! byte what the preview showed. Pure: the library and the project are only read.

use std::collections::BTreeMap;

use crate::apply::{ApplyError, LineMark};
use crate::history::{
    check_version_pins, compose_own_layer, load_history, AppliedTemplate, FileChange, ProjectFiles,
    TemplatePin,
};
use crate::library::Library;
use crate::unapply::release;
use crate::update::{plan_drafted, Drafted, Drafting, UpdatePlan, UpdateRequest};

use super::model::Draft;
use super::preview::{PreviewError, PreviewRequest};
use super::store::compose_draft_removal;

/// The plan of applying a draft: an update's plan of the whole setup, which the caller writes
/// with `plan().write_plan()` once the user agrees, and the marks of each file's lines.
#[derive(Debug)]
pub struct DraftPlan {
    /// The commit the draft was made at.
    pub draft_commit: String,
    /// The commit it was planned at.
    pub commit: String,
    /// The templates the draft holds no pin for, which this plan reads at a commit later than the
    /// draft's: the library changed for them (REQ-009 §2a.2, REQ-010 D8).
    pub changed_templates: Vec<String>,
    plan: UpdatePlan,
    marks: BTreeMap<String, Vec<LineMark>>,
}

impl DraftPlan {
    /// The library changed since the draft was made, for a template it follows: the plan is made
    /// at the current commit and says so, and its identifier is not the one shown before.
    pub fn library_changed(&self) -> bool {
        !self.changed_templates.is_empty()
    }

    /// The files, history, write plan and identifier (ADR-014).
    pub fn plan(&self) -> &UpdatePlan {
        &self.plan
    }

    /// Where each line of the file at `path` comes from after the apply; empty when it is absent.
    pub fn marks(&self, path: &str) -> &[LineMark] {
        self.marks.get(path).map_or(&[], Vec::as_slice)
    }

    /// The update plan and the marks, by path.
    pub(super) fn into_parts(self) -> (UpdatePlan, BTreeMap<String, Vec<LineMark>>) {
        (self.plan, self.marks)
    }
}

/// The plan of applying `request.draft` to the project at `request`'s commit, or the one reason it
/// cannot be planned. Nothing is written.
pub fn plan_draft(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    request: &PreviewRequest,
) -> Result<DraftPlan, PreviewError> {
    let draft = request.draft;
    check_applicable(draft)?;
    let changes = setup_changes(project, request)?;
    let drafting = drafting(library, request, changes).map_err(PreviewError::Plan)?;
    let drafted = drafted(project, request, drafting).map_err(PreviewError::Plan)?;
    let marked = plan_drafted(library, project, drafted);
    let marked = marked.map_err(PreviewError::Plan)?;
    Ok(DraftPlan {
        draft_commit: draft.commit.clone(),
        commit: request.commit.to_string(),
        changed_templates: changed_templates(request),
        plan: marked.plan,
        marks: marked.marks,
    })
}

/// The templates that follow the library (no pin) when it is planned at a commit later than the
/// draft's.
fn changed_templates(request: &PreviewRequest) -> Vec<String> {
    let draft = request.draft;
    if draft.commit == request.commit {
        return Vec::new();
    }
    draft.unpinned().collect()
}

/// The rules of a stored draft, and at least one template: a lock without templates is an
/// unmanaged project to every other plan, so its own-only files could be neither updated nor
/// unapplied. A stored draft may still be empty while it is being made.
fn check_applicable(draft: &Draft) -> Result<(), PreviewError> {
    draft.validate().map_err(PreviewError::Draft)?;
    match draft.instances.is_empty() {
        true => Err(PreviewError::NoTemplate),
        false => Ok(()),
    }
}

/// The draft's own layer stored as the project's, and the draft removed.
fn setup_changes(
    project: &dyn ProjectFiles,
    request: &PreviewRequest,
) -> Result<Vec<FileChange>, PreviewError> {
    let own_layer = compose_own_layer(project, &request.draft.own);
    let mut changes = own_layer.map_err(|error| PreviewError::Plan(error.into()))?;
    let removal = compose_draft_removal(project).map_err(PreviewError::Draft)?;
    changes.extend(removal.changes().iter().cloned());
    Ok(changes)
}

/// How the draft is recorded: each template at the pin the draft holds for it, a version pin
/// checked against its release first; a template without a pin at the request's commit.
fn drafting(
    library: Library<'_>,
    request: &PreviewRequest,
    changes: Vec<FileChange>,
) -> Result<Drafting, ApplyError> {
    let pins = pins_of(request);
    check_version_pins(library.releases, &pins)?;
    Ok(Drafting {
        give_back: release,
        pins,
        changes,
    })
}

fn pins_of(request: &PreviewRequest) -> Vec<AppliedTemplate> {
    let draft = request.draft;
    draft
        .instances
        .iter()
        .map(|instance| AppliedTemplate {
            name: instance.name.clone(),
            source: request.source.to_string(),
            pin: instance
                .pin
                .clone()
                .unwrap_or_else(|| TemplatePin::Commit(request.commit.to_string())),
            presets: instance.presets.clone(),
            values: instance.values.clone(),
        })
        .collect()
}

/// The draft's templates and own layer as one whole onto the project's history, the draft's
/// values replacing the history's.
fn drafted<'a>(
    project: &dyn ProjectFiles,
    request: &PreviewRequest<'a>,
    drafting: Drafting,
) -> Result<Drafted<'a>, ApplyError> {
    let draft = request.draft;
    Ok(Drafted {
        before: load_history(project)?.unwrap_or_default(),
        templates: draft.template_labels(),
        own: &draft.own,
        request: UpdateRequest {
            template: "",
            source: request.source,
            commit: request.commit,
            values: &draft.values,
            project: request.project,
        },
        drafting,
    })
}
