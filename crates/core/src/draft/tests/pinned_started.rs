//! REQ-010 D8: a draft started from a project keeps every pin the project holds and is made at
//! the commit the library is open at, so applying it moves no template.

use std::collections::BTreeMap;

use super::pinned::{builtins, previewed_on};
use crate::apply::{plan_applying_to, ApplyRequest, Applying, PinnedApply};
use crate::draft::{plan_draft, start_draft, Draft, DraftInstance, DraftPlan, PreviewRequest};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, ProjectFiles, TemplatePin, WritePlan};
use crate::library::tests::pinned_templates_support::PinnedTemplates;
use crate::library::tests::version_support::version;
use crate::update::UpdateTo;

/// A project with `coding` applied at 2.0 and `lone` at the first commit, both older than the
/// library's third commit.
fn applied_at_old_pins(library: &PinnedTemplates) -> MemoryProject {
    let mut project = MemoryProject::default();
    for (template, to) in [
        ("coding", UpdateTo::Version(version("2.0"))),
        ("lone", UpdateTo::Commit(library.commits[0].clone())),
    ] {
        let plan = applied(library, &project, template, to);
        project.write_all(&plan).unwrap();
    }
    project
}

// catches: a started draft that drops the project's commit pins, or moves them to the library's
// commit, so applying it moves a template only `ctxm update` should move.
#[test]
fn a_started_draft_keeps_every_pin_and_applying_it_leaves_each_template_where_it_was() {
    let library = PinnedTemplates::new();
    let project = applied_at_old_pins(&library);
    let recorded = load_history(&project).unwrap().unwrap();

    let draft = start_draft(&project, library.opened()).unwrap();

    let held: Vec<_> = draft
        .instances
        .iter()
        .map(|instance| instance.pin.as_ref().unwrap())
        .collect();
    let pins_before: Vec<_> = recorded.templates.iter().map(|t| &t.pin).collect();
    assert_eq!(held, pins_before);
    assert_eq!(held[1], &TemplatePin::Commit(library.commits[0].clone()));
    let planned = planned_on(&library, &project, &draft);
    let pins_after: Vec<_> = planned
        .plan()
        .history()
        .templates
        .iter()
        .map(|t| &t.pin)
        .collect();
    assert_eq!(pins_after, pins_before);
}

// catches: a started draft made at its first template's pin, an old release's commit, so a
// template added to it without a pin is reported changed though the library never moved.
#[test]
fn a_started_draft_is_made_at_the_librarys_commit_whatever_its_templates_are_pinned_to() {
    let library = PinnedTemplates::new();
    let project = applied_at_old_pins(&library);

    let mut draft = start_draft(&project, library.opened()).unwrap();
    draft.instances.push(DraftInstance::plain("nix", None));

    assert_eq!(draft.commit, library.opened());
    let preview = previewed_on(&library, &project, &draft).unwrap();
    assert!(
        preview.changed_templates.is_empty() && !preview.library_changed(),
        "{:?}",
        preview.changed_templates
    );
}

fn planned_on(library: &PinnedTemplates, project: &MemoryProject, draft: &Draft) -> DraftPlan {
    let builtins = builtins();
    let request = PreviewRequest {
        draft,
        source: "local",
        commit: library.opened(),
        project: &builtins,
    };
    plan_draft(library.library(), project, &request).unwrap()
}

fn applied(
    library: &PinnedTemplates,
    project: &MemoryProject,
    template: &str,
    to: UpdateTo,
) -> WritePlan {
    let (builtins, values) = (builtins(), BTreeMap::new());
    let request = ApplyRequest {
        template,
        source: "local",
        commit: library.opened(),
        values: &values,
        project: &builtins,
    };
    match plan_applying_to(library.library(), project, &PinnedApply::plain(request, to)).unwrap() {
        Applying::First(plan) => plan.write_plan().clone(),
        Applying::Added(plan) => plan.write_plan().clone(),
    }
}
