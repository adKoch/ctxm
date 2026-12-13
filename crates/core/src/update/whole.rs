//! Planning a whole (ADR-022 §1–2, §4): the project's templates after the plan, in the order they
//! are flattened, with the own layer on top, rendered, combined onto each file and merged three
//! ways with the disk, then recorded. Every plan takes these steps: update, adding or taking out
//! a template, and applying or previewing a draft.

mod disk;
mod recording;

pub(crate) use recording::{Drafting, Recording};

use disk::{combined_onto, created_folders};

use std::collections::BTreeMap;

use crate::apply::attribution::LineMark;
use crate::apply::fragments::{Fragment, RenderedFragment};
use crate::apply::{check_value_names, fragments, targets, ApplyError};
use crate::draft::OwnFragment;
use crate::history::{own_layer_defaults, History, ProjectFiles};
use crate::library::{
    clashes_of_plan, flatten_listed_with_own, FlatEntry, Library, Listed, OwnLayer, PlanClashes,
};
use crate::rendering::RenderContext;

use super::files::{decide, Before, Decided, FileUpdate};
use super::pinned::listed_at;
use super::plan::{compose, Parts};
use super::writers::Writers;
use super::{UpdatePlan, UpdateRequest};

/// The project's templates after the plan, in the order they are flattened, and where they go.
pub(super) struct Whole<'a> {
    pub before: History,
    pub templates: Vec<String>,
    /// The project's own layer after the plan, on top of every template.
    pub own: &'a [OwnFragment],
    pub request: &'a UpdateRequest<'a>,
    pub recording: Recording,
}

/// A recorded plan, and where each line of each file after it comes from, by path.
pub(crate) struct MarkedPlan {
    pub plan: UpdatePlan,
    pub marks: BTreeMap<String, Vec<LineMark>>,
}

/// The plan of the whole, recorded: history, stored copies and identifier.
pub(super) fn plan_whole(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    whole: Whole,
) -> Result<UpdatePlan, ApplyError> {
    Ok(plan_marked(library, project, whole)?.plan)
}

/// `plan_whole` with the marks of every file's lines (REQ-009 §2.4).
pub(super) fn plan_marked(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    whole: Whole,
) -> Result<MarkedPlan, ApplyError> {
    let planned = plan_files(library, project, &whole)?;
    let (updates, marks) = split_marks(planned.files);
    let parts = Parts {
        request: whole.request,
        before: whole.before,
        history: planned.history,
        fragments: &planned.rendered,
        recording: whole.recording,
        clashes: planned.clashes,
    };
    let plan = compose(parts, updates)?;
    Ok(MarkedPlan { plan, marks })
}

fn split_marks(files: Vec<Decided>) -> (Vec<FileUpdate>, BTreeMap<String, Vec<LineMark>>) {
    let mut marks = BTreeMap::new();
    let updates = files.into_iter().map(|decided| {
        let path = decided.update.review.file.path.clone();
        marks.insert(path, decided.marks);
        decided.update
    });
    (updates.collect(), marks)
}

/// Every file of a whole, before the plan records them, and the clash warning of its templates.
struct Planned {
    history: History,
    rendered: Vec<RenderedFragment>,
    files: Vec<Decided>,
    clashes: PlanClashes,
}

/// The whole's files, and the clashes found from the very templates they were flattened from.
// One step per stage of the whole reads better than parts taking four arguments each: 22 lines.
fn plan_files(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    whole: &Whole,
) -> Result<Planned, ApplyError> {
    let mut history = history_after(whole);
    check_value_names(&history.values)?;
    let listed = listed_at(library, &history.templates, whole.request.commit)?;
    let rendered = render(library, whole, &listed, &history.values)?;
    history.defaults = own_layer_defaults(whole.own, &rendered.template_variables);
    let writers = Writers::read(library, &listed, &rendered.context)?;
    let reading = reading_before(project, whole, &writers);
    let theirs = targets::combine(&|path| combined_onto(&reading, path), &rendered.fragments)?;
    let files = decide(&reading, theirs)?;
    history.folders.extend(created_folders(project, &files)?);
    Ok(Planned {
        history,
        rendered: rendered.fragments,
        files,
        clashes: clashes_of_plan(library, &listed, whole.request.commit),
    })
}

/// What the files are decided from: the project and the history before, the writers read.
fn reading_before<'a>(
    project: &'a dyn ProjectFiles,
    whole: &'a Whole,
    writers: &'a Writers,
) -> Before<'a> {
    Before {
        project,
        history: &whole.before,
        writers,
        templates: &whole.templates,
        own: whole.own,
        give_back: whole.recording.give_back(),
    }
}

/// The history before with the whole's templates in its order, at the pins the plan records
/// (`Recording::pins_after`), and the values after. The files are left out, as each is recorded
/// on its own, and the kept template defaults, known once the whole is flattened.
fn history_after(whole: &Whole) -> History {
    let (before, request) = (&whole.before, whole.request);
    History {
        templates: whole.recording.pins_after(before, &whole.templates),
        values: whole.recording.values_after(before, request),
        defaults: BTreeMap::new(),
        files: Vec::new(),
        folders: whole.before.folders.clone(),
    }
}

/// A whole's fragments rendered, the templates' variable defaults, and the active render context.
struct RenderedWhole {
    fragments: Vec<RenderedFragment>,
    template_variables: BTreeMap<String, String>,
    context: RenderContext,
}

/// The whole's fragments, each template read as `listed` says, rendered with the history's values
/// (ADR-007).
fn render(
    library: Library<'_>,
    whole: &Whole,
    listed: &[Listed],
    values: &BTreeMap<String, String>,
) -> Result<RenderedWhole, ApplyError> {
    let own = OwnLayer {
        fragments: whole.own,
        folder: whole.recording.own_folder(),
    };
    let flattened = flatten_listed_with_own(library, listed, own)?;
    let context = RenderContext::new(&flattened.variables, values, whole.request.project);
    let entries = fragments::render_targets(&flattened.entries, &context)?;
    let fragments = read_fragments(library, entries, whole.own)?;
    Ok(RenderedWhole {
        fragments: fragments::render(fragments, &context)?,
        template_variables: flattened.variables,
        context,
    })
}

/// A template's fragments come from the library; the own layer's, last and in its order
/// (`flatten_with_own`), from the draft or `.ctxm/own/`. An own fragment is never executable.
fn read_fragments(
    library: Library<'_>,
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
