//! REQ-010 A1.3, A1.4, D7: a template is applied at its latest version, a version it is given or
//! a commit; one never released is refused unless a commit is named.

use std::collections::BTreeMap;

use crate::apply::{choose_pin, plan_applying_to, ApplyError, ApplyRequest, Applying, PinnedApply};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::tests::pin_support::version_pin;
use crate::history::{History, TemplatePin};
use crate::library::tests::pinned_templates_support::PinnedTemplates;
use crate::library::tests::version_support::version;
use crate::rendering::ProjectBuiltins;
use crate::update::UpdateTo;

fn applying(
    library: &PinnedTemplates,
    project: &MemoryProject,
    template: &str,
    to: UpdateTo,
) -> Result<Applying, ApplyError> {
    let builtins = ProjectBuiltins {
        name: "demo".to_string(),
        path: "/work/demo".to_string(),
    };
    let values = BTreeMap::new();
    let request = ApplyRequest {
        template,
        source: "local",
        commit: library.opened(),
        values: &values,
        project: &builtins,
    };
    plan_applying_to(library.library(), project, &PinnedApply { request, to })
}

/// The history and file `path` after the plan, whether it was the first template or an added one.
fn after(applying: Applying, path: &str) -> (History, String) {
    let (history, files) = match applying {
        Applying::First(plan) => {
            let files = plan.files().iter();
            let files = files.map(|file| (file.path.clone(), file.content.clone()));
            (plan.history().clone(), files.collect::<Vec<_>>())
        }
        Applying::Added(plan) => {
            let files = plan.files().iter();
            let files = files.filter_map(|file| Some((file.path.clone(), file.content.clone()?)));
            (plan.history().clone(), files.collect())
        }
    };
    let content = files.into_iter().find(|(file, _)| file == path).unwrap().1;
    (history, String::from_utf8(content).unwrap())
}

fn pin_of<'a>(history: &'a History, template: &str) -> &'a TemplatePin {
    &history
        .templates
        .iter()
        .find(|t| t.name == template)
        .unwrap()
        .pin
}

#[test]
fn a_template_with_no_version_named_is_applied_at_its_latest() {
    let library = PinnedTemplates::new();
    let plan = applying(
        &library,
        &MemoryProject::default(),
        "coding",
        UpdateTo::Latest,
    )
    .unwrap();
    let (history, content) = after(plan, "coding.txt");
    assert_eq!(content, "v2");
    assert_eq!(
        pin_of(&history, "coding"),
        &version_pin("2.1-a", &library.commits[1])
    );
}

#[test]
fn a_named_version_is_applied_even_when_it_is_older() {
    let library = PinnedTemplates::new();
    let to = UpdateTo::Version(version("2.0"));
    let plan = applying(&library, &MemoryProject::default(), "coding", to).unwrap();
    let (history, content) = after(plan, "coding.txt");
    assert_eq!(content, "v1");
    assert_eq!(
        pin_of(&history, "coding"),
        &version_pin("2.0", &library.commits[0])
    );
}

#[test]
fn a_commit_is_applied_as_a_commit_pin_with_its_full_id() {
    let library = PinnedTemplates::new();
    let abbreviated = library.commits[0][..8].to_string();
    let plan = applying(
        &library,
        &MemoryProject::default(),
        "coding",
        UpdateTo::Commit(abbreviated),
    )
    .unwrap();
    let (history, content) = after(plan, "coding.txt");
    assert_eq!(content, "v1");
    assert_eq!(
        pin_of(&history, "coding"),
        &TemplatePin::Commit(library.commits[0].clone())
    );
}

#[test]
fn a_template_never_released_is_refused_naming_release_and_commit() {
    let library = PinnedTemplates::new();
    let refused = applying(
        &library,
        &MemoryProject::default(),
        "lone",
        UpdateTo::Latest,
    )
    .unwrap_err();
    assert_eq!(refused, ApplyError::NeverReleased("lone".to_string()));
    let words = refused.to_string();
    assert!(
        words.contains("ctxm template release") && words.contains("--commit <id>"),
        "{words}"
    );
}

#[test]
fn a_template_never_released_is_applied_when_a_commit_is_named() {
    let library = PinnedTemplates::new();
    let to = UpdateTo::Commit(library.commits[2].clone());
    let plan = applying(&library, &MemoryProject::default(), "lone", to).unwrap();
    let (history, _) = after(plan, "lone.txt");
    assert_eq!(
        pin_of(&history, "lone"),
        &TemplatePin::Commit(library.commits[2].clone())
    );
}

#[test]
fn a_version_the_template_has_no_release_of_is_refused() {
    let library = PinnedTemplates::new();
    let to = UpdateTo::Version(version("9.9"));
    let refused = choose_pin(library.library(), "coding", &to).unwrap_err();
    assert!(matches!(refused, ApplyError::Library(_)), "{refused}");
}

#[test]
fn a_branch_or_revision_is_not_a_commit() {
    let library = PinnedTemplates::new();
    let to = UpdateTo::Commit("HEAD~1".to_string());
    let refused = choose_pin(library.library(), "coding", &to).unwrap_err();
    assert_eq!(refused, ApplyError::UnknownCommit("HEAD~1".to_string()));
}

#[test]
fn a_template_added_keeps_the_pins_the_others_have() {
    let library = PinnedTemplates::new();
    let mut project = MemoryProject::default();
    let to = UpdateTo::Version(version("2.0"));
    let Applying::First(first) = applying(&library, &project, "coding", to).unwrap() else {
        panic!("coding was not the first template");
    };
    crate::history::ProjectFiles::write_all(&mut project, first.write_plan()).unwrap();

    let plan = applying(&library, &project, "nix", UpdateTo::Latest).unwrap();

    let (history, _) = after(plan, "nix.txt");
    assert_eq!(
        pin_of(&history, "coding"),
        &version_pin("2.0", &library.commits[0])
    );
    assert_eq!(
        pin_of(&history, "nix"),
        &version_pin("1.0", &library.commits[0])
    );
}
