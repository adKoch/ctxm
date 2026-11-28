//! REQ-010 D8: a draft holds a pin per template; previewing and applying plan at those pins, and
//! the library changed only for the templates that follow it.

use std::collections::BTreeMap;

use crate::apply::{plan_applying_to, ApplyRequest, Applying, PinnedApply};
use crate::draft::{
    plan_draft, preview_draft, start_draft, Draft, DraftPreview, PreviewError, PreviewRequest,
};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::tests::pin_support::version_pin;
use crate::history::{load_history, PinError, ProjectFiles, TemplatePin};
use crate::library::tests::pinned_templates_support::PinnedTemplates;
use crate::library::tests::version_support::version;
use crate::rendering::ProjectBuiltins;
use crate::update::UpdateTo;

fn builtins() -> ProjectBuiltins {
    ProjectBuiltins {
        name: "demo".to_string(),
        path: "/work/demo".to_string(),
    }
}

pub(super) fn draft_of(library: &PinnedTemplates, pins: &[(&str, TemplatePin)]) -> Draft {
    Draft {
        templates: vec!["coding".to_string(), "nix".to_string()],
        pins: pins
            .iter()
            .map(|(n, p)| (n.to_string(), p.clone()))
            .collect(),
        commit: library.commits[0].clone(),
        ..Draft::default()
    }
}

fn previewed(library: &PinnedTemplates, draft: &Draft) -> Result<DraftPreview, PreviewError> {
    let builtins = builtins();
    let request = PreviewRequest {
        draft,
        source: "local",
        commit: library.opened(),
        project: &builtins,
    };
    preview_draft(library.library(), &MemoryProject::default(), &request)
}

fn content(preview: &DraftPreview, path: &str) -> String {
    let file = preview.file(path).unwrap().file.content.clone();
    String::from_utf8(file.unwrap()).unwrap()
}

#[test]
fn a_draft_with_a_version_pin_previews_at_that_version_and_the_others_at_the_library() {
    let library = PinnedTemplates::new();
    let draft = draft_of(
        &library,
        &[("coding", version_pin("2.1-a", &library.commits[1]))],
    );

    let preview = previewed(&library, &draft).unwrap();

    assert_eq!(content(&preview, "coding.txt"), "v2");
    assert_eq!(content(&preview, "nix.txt"), "nix");
}

#[test]
fn a_draft_without_a_pin_plans_a_template_at_the_commit_the_library_is_opened_at() {
    let library = PinnedTemplates::new();
    let preview = previewed(&library, &draft_of(&library, &[])).unwrap();
    assert_eq!(content(&preview, "coding.txt"), "v3");
}

#[test]
fn applying_a_draft_records_each_templates_pin() {
    let library = PinnedTemplates::new();
    let pin = version_pin("2.0", &library.commits[0]);
    let draft = draft_of(&library, &[("coding", pin.clone())]);
    let builtins = builtins();
    let request = PreviewRequest {
        draft: &draft,
        source: "local",
        commit: library.opened(),
        project: &builtins,
    };

    let plan = plan_draft(library.library(), &MemoryProject::default(), &request).unwrap();

    let recorded: Vec<_> = plan
        .plan()
        .history()
        .templates
        .iter()
        .map(|t| &t.pin)
        .collect();
    let followed = TemplatePin::Commit(library.opened().to_string());
    assert_eq!(recorded, [&pin, &followed]);
}

#[test]
fn the_library_changed_only_for_the_templates_that_follow_it() {
    let library = PinnedTemplates::new();
    let pinned = [("coding", version_pin("2.0", &library.commits[0]))];

    let some = previewed(&library, &draft_of(&library, &pinned)).unwrap();
    assert_eq!(some.changed_templates, ["nix"]);
    assert!(some.library_changed());

    let nix = ("nix", version_pin("1.0", &library.commits[0]));
    let all = previewed(&library, &draft_of(&library, &[pinned[0].clone(), nix])).unwrap();
    assert!(all.changed_templates.is_empty() && !all.library_changed());
}

#[test]
fn a_version_pin_whose_release_moved_is_refused() {
    let library = PinnedTemplates::new();
    let moved = version_pin("2.0", &library.commits[1]);
    let draft = draft_of(&library, &[("coding", moved)]);

    let refused = previewed(&library, &draft).unwrap_err();

    let PreviewError::Plan(crate::apply::ApplyError::Pin(error)) = refused else {
        panic!("not refused as a moved release: {refused}");
    };
    assert!(matches!(*error, PinError::Moved { .. }));
}

#[test]
fn a_started_draft_keeps_every_pin_and_applying_it_leaves_each_template_where_it_was() {
    let library = PinnedTemplates::new();
    let mut project = MemoryProject::default();
    for (template, to) in [
        ("coding", UpdateTo::Version(version("2.0"))),
        ("lone", UpdateTo::Commit(library.commits[0].clone())),
    ] {
        let plan = applied(&library, &project, template, to);
        project.write_all(&plan).unwrap();
    }
    let recorded = load_history(&project).unwrap().unwrap();

    let draft = start_draft(&project, library.opened()).unwrap();

    let held: Vec<_> = draft
        .templates
        .iter()
        .map(|name| &draft.pins[name])
        .collect();
    let pins_before: Vec<_> = recorded.templates.iter().map(|t| &t.pin).collect();
    assert_eq!(held, pins_before);
    assert_eq!(held[1], &TemplatePin::Commit(library.commits[0].clone()));
    let planned = previewed_on(&library, &project, &draft);
    let pins_after: Vec<_> = planned
        .plan()
        .history()
        .templates
        .iter()
        .map(|t| &t.pin)
        .collect();
    assert_eq!(pins_after, pins_before);
}

fn previewed_on(
    library: &PinnedTemplates,
    project: &MemoryProject,
    draft: &Draft,
) -> crate::draft::DraftPlan {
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
) -> crate::history::WritePlan {
    let (builtins, values) = (builtins(), BTreeMap::new());
    let request = ApplyRequest {
        template,
        source: "local",
        commit: library.opened(),
        values: &values,
        project: &builtins,
    };
    match plan_applying_to(library.library(), project, &PinnedApply { request, to }).unwrap() {
        Applying::First(plan) => plan.write_plan().clone(),
        Applying::Added(plan) => plan.write_plan().clone(),
    }
}
