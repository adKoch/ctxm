//! Planning a whole (ADR-022 §1–2, §4): the project's templates after the plan, in the order they
//! are flattened, with the own layer on top, rendered, combined onto each file and merged three
//! ways with the disk. Every plan takes these steps: update, adding or taking out a template,
//! and a draft's preview, which stops before the plan is recorded.

use std::collections::BTreeMap;

use crate::apply::fragments::{Fragment, RenderedFragment};
use crate::apply::{check_value_names, fragments, targets, ApplyError};
use crate::draft::OwnFragment;
use crate::history::{History, ProjectFiles};
use crate::library::{flatten_with_own, FlatEntry, LibraryStore};
use crate::rendering::RenderContext;

use super::error::UpdateError;
use super::files::{combined_onto, created_folders, decide, Before, Decided, GiveBack};
use super::plan::{compose, history_after, Parts};
use super::writers::Writers;
use super::{UpdatePlan, UpdateRequest};

/// The project's templates after the plan, in the order they are flattened, and where they go.
pub(super) struct Whole<'a> {
    pub before: History,
    pub templates: Vec<String>,
    /// The project's own layer, on top of every template; only a draft has one so far.
    pub own: &'a [OwnFragment],
    pub request: &'a UpdateRequest<'a>,
    /// Set when a template is taken out (`plan_taken_out`).
    pub give_back: Option<GiveBack>,
}

/// The plan of the whole, recorded: history, stored copies and identifier.
pub(super) fn plan_whole(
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
    let updates = planned.files.into_iter().map(|file| file.update).collect();
    compose(parts, updates)
}

/// Every file of a whole, before the plan records them.
pub(super) struct Planned {
    pub history: History,
    pub rendered: Vec<RenderedFragment>,
    pub files: Vec<Decided>,
}

pub(super) fn plan_files(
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
