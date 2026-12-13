//! REQ-010 D8: a draft holds a pin per template; previewing and applying plan at those pins, and
//! the library changed only for the templates that follow it.

use crate::draft::{
    plan_draft, preview_draft, Draft, DraftInstance, DraftPreview, PreviewError, PreviewRequest,
};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::tests::pin_support::version_pin;
use crate::history::{PinError, TemplatePin};
use crate::library::tests::pinned_templates_support::PinnedTemplates;
use crate::rendering::ProjectBuiltins;

pub(super) fn builtins() -> ProjectBuiltins {
    ProjectBuiltins {
        name: "demo".to_string(),
        path: "/work/demo".to_string(),
    }
}

pub(super) fn draft_of(library: &PinnedTemplates, pins: &[(&str, TemplatePin)]) -> Draft {
    let pin_of = |name: &str| {
        pins.iter()
            .find(|(n, _)| *n == name)
            .map(|(_, p)| p.clone())
    };
    Draft {
        instances: vec![
            DraftInstance::plain("coding", pin_of("coding")),
            DraftInstance::plain("nix", pin_of("nix")),
        ],
        commit: library.commits[0].clone(),
        ..Draft::default()
    }
}

/// `draft` previewed on `project` with the library open at its third commit.
pub(super) fn previewed_on(
    library: &PinnedTemplates,
    project: &MemoryProject,
    draft: &Draft,
) -> Result<DraftPreview, PreviewError> {
    let builtins = builtins();
    let request = PreviewRequest {
        draft,
        source: "local",
        commit: library.opened(),
        project: &builtins,
    };
    preview_draft(library.library(), project, &request)
}

fn previewed(library: &PinnedTemplates, draft: &Draft) -> Result<DraftPreview, PreviewError> {
    previewed_on(library, &MemoryProject::default(), draft)
}

fn content(preview: &DraftPreview, path: &str) -> String {
    let file = preview.file(path).unwrap().file.content.clone();
    String::from_utf8(file.unwrap()).unwrap()
}

// catches: a draft's version pin ignored, so its template previews as the library is now.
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

// catches: a template without a pin read at the draft's commit or a release, not at the commit
// the library is opened at, as a draft was planned before pins.
#[test]
fn a_draft_without_a_pin_plans_a_template_at_the_commit_the_library_is_opened_at() {
    let library = PinnedTemplates::new();
    let preview = previewed(&library, &draft_of(&library, &[])).unwrap();
    assert_eq!(content(&preview, "coding.txt"), "v3");
}

// catches: an applied draft that records every template at the request's commit, losing the
// version pins it held.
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

// catches: "the library changed" reported for a pinned template, which a later commit never
// changes, or not reported for one that follows the library.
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

// catches: a draft's version pin whose tag moved read at the commit it records, or at the one
// the tag names now, instead of refused.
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
