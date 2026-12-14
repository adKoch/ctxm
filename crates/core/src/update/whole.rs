//! Planning a whole (ADR-022 §1–2, §4; REQ-014 §3): each template instance is flattened and
//! rendered with its own walk and 5-layer `RenderContext`, identical shared targets across
//! instances are deduplicated while recording all emitting instances in `ManagedFile.templates`,
//! the own layer renders on top with project-wide values and defaults, and every target is
//! combined and merged three ways with the disk.

mod disk;
mod recording;

pub(crate) use recording::{Drafting, Recording};

use disk::{combined_onto, created_folders};

use std::collections::BTreeMap;

use crate::apply::attribution::LineMark;
use crate::apply::fragments::{Fragment, RenderedFragment};
use crate::apply::render_instance::{deduplicate_shared, render_instance, InstanceRender};
use crate::apply::{check_value_names, fragments, targets, ApplyError};
use crate::draft::OwnFragment;
use crate::history::{own_layer_defaults, History, ProjectFiles};
use crate::library::{
    clashes_of_plan, own_entries, ClashContext, ClashInstance, Library, Listed, OwnLayer,
    PlanClashRequest, PlanClashes,
};
use crate::rendering::RenderContext;

use super::files::{decide, Before, Decided, FileUpdate};
use super::pinned::listed_at;
use super::plan::{compose, Parts};
use super::writers::Writers;
use super::{UpdatePlan, UpdateRequest};

/// The project's template instance labels after the plan, in project order, and where they go.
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
// One step per stage of the whole reads better than parts taking four arguments each: 24 lines.
fn plan_files(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    whole: &Whole,
) -> Result<Planned, ApplyError> {
    let mut history = history_after(whole);
    check_all_values(&history)?;
    let listed = listed_at(library, &history.templates, whole.request.commit)?;
    let render_input = WholeRender {
        whole,
        listed: &listed,
        history: &history,
    };
    let rendered = render(library, &render_input)?;
    let clashes = plan_clashes(library, &render_input);
    history.defaults = own_layer_defaults(whole.own, &rendered.template_variables);
    let reading = reading_before(project, whole, &rendered.writers);
    let theirs = targets::combine(&|path| combined_onto(&reading, path), &rendered.fragments)?;
    let files = decide(&reading, theirs)?;
    history.folders.extend(created_folders(project, &files)?);
    Ok(Planned {
        history,
        rendered: rendered.fragments,
        files,
        clashes,
    })
}

fn plan_clashes(library: Library<'_>, input: &WholeRender<'_>) -> PlanClashes {
    let instances: Vec<ClashInstance<'_>> = input
        .listed
        .iter()
        .zip(&input.history.templates)
        .map(|(entry, instance)| ClashInstance {
            listed: entry,
            presets: &instance.presets,
            values: &instance.values,
        })
        .collect();
    let context = ClashContext {
        project_values: Some(&input.history.values),
        project: Some(input.whole.request.project),
    };
    clashes_of_plan(
        library,
        &PlanClashRequest {
            instances: &instances,
            opened: input.whole.request.commit,
            context,
        },
    )
}

fn check_all_values(history: &History) -> Result<(), ApplyError> {
    check_value_names(&history.values)?;
    for instance in &history.templates {
        check_value_names(&instance.values)?;
    }
    Ok(())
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
/// (`Recording::pins_after`), and the values after.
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

/// A whole's deduplicated rendered fragments, accumulated template defaults, and writers map.
struct RenderedWhole {
    fragments: Vec<RenderedFragment>,
    template_variables: BTreeMap<String, String>,
    writers: Writers,
}

/// Inputs for rendering a whole's instances and own layer.
struct WholeRender<'a> {
    whole: &'a Whole<'a>,
    listed: &'a [Listed],
    history: &'a History,
}

/// Flattens and renders each instance with its own walk and 5-layer `RenderContext`, builds
/// `Writers` before deduplicating identical shared targets, and renders `.ctxm/own/` on top with
/// project-wide values and accumulated template defaults.
fn render(library: Library<'_>, input: &WholeRender<'_>) -> Result<RenderedWhole, ApplyError> {
    let mut all_fragments = Vec::new();
    let mut template_variables = BTreeMap::new();
    for (entry, instance) in input.listed.iter().zip(&input.history.templates) {
        let output = render_instance(
            library,
            &InstanceRender {
                listed: entry,
                instance,
                project_values: &input.history.values,
                project: input.whole.request.project,
            },
        )?;
        all_fragments.extend(output.fragments);
        template_variables.extend(output.template_variables);
    }
    let writers = Writers::from_fragments(&all_fragments);
    let own_rendered = render_own(input.whole, &template_variables, &input.history.values)?;
    all_fragments.extend(own_rendered);
    Ok(RenderedWhole {
        fragments: deduplicate_shared(all_fragments),
        template_variables,
        writers,
    })
}

fn render_own(
    whole: &Whole,
    template_variables: &BTreeMap<String, String>,
    project_values: &BTreeMap<String, String>,
) -> Result<Vec<RenderedFragment>, ApplyError> {
    if whole.own.is_empty() {
        return Ok(Vec::new());
    }
    let own = OwnLayer {
        fragments: whole.own,
        folder: whole.recording.own_folder(),
    };
    let entries = own_entries(own)?;
    let context = RenderContext::new(template_variables, project_values, whole.request.project);
    let fragments: Vec<Fragment> = entries
        .into_iter()
        .zip(whole.own)
        .map(|(entry, fragment)| Fragment {
            entry,
            bytes: fragment.content.clone(),
            executable: false,
        })
        .collect();
    fragments::render(fragments, &context)
}
