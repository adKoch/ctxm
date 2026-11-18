//! Planning an update: bringing the changes of every template of a project at a newer library
//! commit into the project, keeping local edits and marking conflicts (ADR-004, ADR-007, ADR-008,
//! ADR-014). The project's templates are flattened as one whole in the order the history keeps
//! them (ADR-022 §1–2), and every managed file is re-rendered and merged three ways: the stored
//! `rendered` copy is the base, the file on disk is ours, the new render is theirs. Pure: the
//! library and the project are only read, and the caller writes `UpdatePlan::write_plan` once
//! the user agrees. A draft's whole, with the project's own layer on top, is planned with the
//! same steps (`plan_drafted`, ADR-022 §4).

// Over 200 lines: the whole's planning moves to its own file outside TSK-160's scope
// (proposed: update-whole-planning-file.md).
mod error;
pub(crate) mod files;
mod identity;
mod kept;
pub(crate) mod merge;
mod new_target;
mod plan;
mod released;
mod up_to_date;
mod writers;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

pub use error::UpdateError;
pub use plan::{UpdateChange, UpdatePlan, UpdatedFile};

use crate::apply::fragments::{Fragment, RenderedFragment};
use crate::apply::{check_value_names, fragments, targets, ApplyError, ApplyRequest};
use crate::draft::OwnFragment;
use crate::history::{load_history, History, ProjectFiles};
use crate::library::{flatten_with_own, FlatEntry, LibraryStore};
use crate::rendering::{ProjectBuiltins, RenderContext};

pub(crate) use files::Decided;
use files::{combined_onto, created_folders, decide, Before, GiveBack};
use plan::{compose, history_after, Parts};
use writers::Writers;

/// The pin every template of the project goes to. `source` and `commit` pin the library the
/// store reads; they go into the history as they are.
#[derive(Debug, Clone, Copy)]
pub struct UpdateRequest<'a> {
    /// A template the project must have applied; every template of the project is updated.
    pub template: &'a str,
    pub source: &'a str,
    pub commit: &'a str,
    /// Values that win over the project's values in the history (ADR-007), and are kept there.
    pub values: &'a BTreeMap<String, String>,
    pub project: &'a ProjectBuiltins,
}

impl<'a> UpdateRequest<'a> {
    fn as_apply(&self) -> ApplyRequest<'a> {
        ApplyRequest {
            template: self.template,
            source: self.source,
            commit: self.commit,
            values: self.values,
            project: self.project,
        }
    }
}

/// The plan of updating every template of the project that applied `request.template`, or the
/// one reason it cannot be planned. Nothing is written: the project is only read.
pub fn plan_update(
    library: &dyn LibraryStore,
    project: &dyn ProjectFiles,
    request: &UpdateRequest,
) -> Result<UpdatePlan, UpdateError> {
    let before = applied_history(project, request.template)?;
    let templates = template_names(&before);
    let whole = Whole {
        before,
        templates,
        own: &[],
        request,
        give_back: None,
    };
    plan_whole(library, project, whole)
}

/// The plan of adding `request.template` at the end of the project's templates, `before` (one
/// or more): the new whole is planned as an update to the request's commit (ADR-022 §1–2), so
/// the owner's edits and the other templates' parts are kept. The caller checked that the
/// template is not listed yet.
pub(crate) fn plan_added(
    library: &dyn LibraryStore,
    project: &dyn ProjectFiles,
    added: Added,
) -> Result<UpdatePlan, UpdateError> {
    let mut templates = template_names(&added.before);
    templates.push(added.request.template.to_string());
    let whole = Whole {
        before: added.before,
        templates,
        own: &[],
        request: &added.request,
        give_back: None,
    };
    plan_whole(library, project, whole)
}

/// A template added to a project: the history before, and the apply's request as an update's.
pub(crate) struct Added<'a> {
    pub before: History,
    pub request: UpdateRequest<'a>,
}

/// The plan of taking `out.request.template` out of the project's templates, `out.before` (two
/// or more): the others are planned as one whole at the request's pin (ADR-022 §2), and the
/// files none of them writes are given back by `out.give_back`. The caller checked that the
/// template is listed.
pub(crate) fn plan_taken_out(
    library: &dyn LibraryStore,
    project: &dyn ProjectFiles,
    out: TakenOut,
) -> Result<UpdatePlan, UpdateError> {
    let mut templates = template_names(&out.before);
    templates.retain(|name| name != out.request.template);
    let whole = Whole {
        before: out.before,
        templates,
        own: &[],
        request: &out.request,
        give_back: Some(out.give_back),
    };
    plan_whole(library, project, whole)
}

/// A template taken out of a project: the history before, the request naming it with the pin
/// of the templates left, and how a file only it wrote is given back.
pub(crate) struct TakenOut<'a> {
    pub before: History,
    pub request: UpdateRequest<'a>,
    pub give_back: GiveBack,
}

/// A draft's whole (ADR-022 §4): its templates in order with its own layer on top, planned onto
/// the project's history `before` (empty for a new folder) at the request's pin.
pub(crate) struct Drafted<'a> {
    pub before: History,
    pub templates: Vec<String>,
    pub own: &'a [OwnFragment],
    /// Its `template` names none of the draft's: only a plan's identifier would read it.
    pub request: UpdateRequest<'a>,
}

/// Every file of a draft's whole, planned with the steps of every other plan, and the marks of
/// its lines. Nothing is recorded: a preview shows the files (REQ-009 §2.4, §3).
pub(crate) fn plan_drafted(
    library: &dyn LibraryStore,
    project: &dyn ProjectFiles,
    drafted: Drafted,
) -> Result<Vec<Decided>, UpdateError> {
    let whole = Whole {
        before: drafted.before,
        templates: drafted.templates,
        own: drafted.own,
        request: &drafted.request,
        give_back: None,
    };
    Ok(plan_files(library, project, &whole)?.files)
}

/// The project's templates after the plan, in the order they are flattened, and where they go.
struct Whole<'a> {
    before: History,
    templates: Vec<String>,
    /// The project's own layer, on top of every template; only a draft has one so far.
    own: &'a [OwnFragment],
    request: &'a UpdateRequest<'a>,
    /// Set when a template is taken out (`plan_taken_out`).
    give_back: Option<GiveBack>,
}

fn plan_whole(
    library: &dyn LibraryStore,
    project: &dyn ProjectFiles,
    whole: Whole,
) -> Result<UpdatePlan, UpdateError> {
    let planned = plan_files(library, project, &whole)?;
    let parts = Parts {
        request: whole.request,
        before: whole.before,
        history: planned.history,
        fragments: &planned.rendered,
        taking_out: whole.give_back.is_some(),
    };
    compose(
        parts,
        planned.files.into_iter().map(|file| file.update).collect(),
    )
}

/// Every file of a whole, before the plan records them.
struct Planned {
    history: History,
    rendered: Vec<RenderedFragment>,
    files: Vec<Decided>,
}

fn plan_files(
    library: &dyn LibraryStore,
    project: &dyn ProjectFiles,
    whole: &Whole,
) -> Result<Planned, UpdateError> {
    let mut history = history_after(&whole.before, &whole.templates, whole.request);
    check_value_names(&history.values)?;
    let rendered = render(library, whole, &history.values)?;
    let writers = Writers::read(library, &whole.templates)?;
    let reading = Before {
        project,
        history: &whole.before,
        writers: &writers,
        give_back: whole.give_back,
    };
    let theirs = targets::combine(&|path| combined_onto(&reading, path), &rendered)?;
    let files = decide(&reading, theirs)?;
    history.folders.extend(created_folders(project, &files)?);
    Ok(Planned {
        history,
        rendered,
        files,
    })
}

/// The project's templates in the order the history keeps them. The whole is flattened from
/// these names; its joined name is never recorded.
pub(crate) fn template_names(history: &History) -> Vec<String> {
    let names = history
        .templates
        .iter()
        .map(|template| template.name.clone());
    names.collect()
}

/// The whole's fragments at the new commit, rendered with the history's values (ADR-007).
fn render(
    library: &dyn LibraryStore,
    whole: &Whole,
    values: &BTreeMap<String, String>,
) -> Result<Vec<RenderedFragment>, UpdateError> {
    let flattened = flatten_with_own(library, &whole.templates, whole.own)?;
    let fragments = read_fragments(library, flattened.entries, whole.own)?;
    let context = RenderContext::new(&flattened.variables, values, whole.request.project);
    Ok(fragments::render(fragments, &context)?)
}

/// A template's fragments come from the library; the own layer's, last and in the draft's order
/// (`flatten_with_own`), from the draft. An own fragment is never executable.
fn read_fragments(
    library: &dyn LibraryStore,
    entries: Vec<FlatEntry>,
    own: &[OwnFragment],
) -> Result<Vec<Fragment>, ApplyError> {
    let (own_entries, template_entries): (Vec<_>, Vec<_>) =
        entries.into_iter().partition(FlatEntry::is_own);
    let mut fragments = fragments::read(library, &template_entries)?;
    let own_fragments = own_entries
        .into_iter()
        .zip(own)
        .map(|(entry, fragment)| Fragment {
            entry,
            bytes: fragment.content.clone(),
            executable: false,
        });
    fragments.extend(own_fragments);
    Ok(fragments)
}

fn applied_history(project: &dyn ProjectFiles, template: &str) -> Result<History, UpdateError> {
    let history = load_history(project)?;
    let applied = history.filter(|history| history.templates.iter().any(|t| t.name == template));
    applied.ok_or_else(|| UpdateError::NotApplied(template.to_string()))
}
