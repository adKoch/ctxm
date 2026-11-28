//! A project's version facts (REQ-010 §2.5, f, g): each template read at its pin, never now.

mod order;
mod refusals;
mod remedies;

use super::{project_versions, ClashEntry, ProjectWarning};
use crate::history::{AppliedTemplate, TemplatePin};
use crate::library::group_clashes as group;
use crate::library::tests::two_versions_support::{linking, TwoVersions};
use crate::library::tests::version_support::version;
use crate::library::{Clash, LayerPin};

fn applied(name: &str, pin: TemplatePin) -> AppliedTemplate {
    AppliedTemplate {
        name: name.to_string(),
        source: "local".to_string(),
        pin,
    }
}

fn at_version(library: &TwoVersions, template: &str, text: &str) -> AppliedTemplate {
    let commit = library.release(template, text).commit;
    let pin = TemplatePin::Version {
        version: version(text),
        commit,
    };
    applied(template, pin)
}

fn warnings(library: &TwoVersions, templates: &[AppliedTemplate]) -> Vec<ProjectWarning> {
    project_versions(library.library(), templates)
        .unwrap()
        .warnings
}

fn newer(template: &str, pinned: &str, latest: &str) -> ProjectWarning {
    ProjectWarning::NewerVersion {
        template: template.to_string(),
        pinned: version(pinned),
        latest: version(latest),
    }
}

// catches: a used template left at an old version without a word (REQ-010 §2.5).
#[test]
fn a_template_pinned_below_its_latest_version_has_a_newer_one() {
    let library = TwoVersions::new();

    let found = warnings(&library, &[at_version(&library, "coding", "2.0")]);

    assert_eq!(found, [newer("coding", "2.0", "3.0")]);
}

// catches: the latest version reported as having a newer one.
#[test]
fn a_template_pinned_to_its_latest_version_has_no_warning() {
    let library = TwoVersions::new();

    let found = warnings(&library, &[at_version(&library, "coding", "3.0")]);

    assert_eq!(found, []);
}

// catches: a never-released template shown as a plain commit pin (REQ-010 f).
#[test]
fn a_template_never_released_is_unreleased() {
    let library = TwoVersions::new();
    let commit = library.release("coding", "3.0").commit;
    let pin = TemplatePin::Commit(commit.clone());

    let found = warnings(&library, &[applied("extra", pin)]);

    let expected = ProjectWarning::Unreleased {
        template: "extra".to_string(),
        commit,
    };
    assert_eq!(found, [expected]);
}

// catches: a link read from the library now (`python` links `coding@2.0` now and at 1.2) instead
// of from the release the project pinned: python@1.1 links the latest, so it is no older link.
#[test]
fn a_link_is_read_where_the_project_pinned_its_template() {
    let library = TwoVersions::new();
    let at_1_0 = warnings(&library, &[at_version(&library, "python", "1.0")]);
    let at_1_1 = warnings(&library, &[at_version(&library, "python", "1.1")]);

    let links_older = ProjectWarning::LinksOlder {
        template: "python".to_string(),
        linked: "coding".to_string(),
        links: version("2.0"),
        latest: version("3.0"),
    };
    assert_eq!(at_1_0, [newer("python", "1.0", "1.2"), links_older]);
    assert_eq!(at_1_1, [newer("python", "1.1", "1.2")]);
}

// catches: a project's templates clashing at the library now, so a pin below the latest is warned
// as the library's present template, and the pair of pins is lost.
#[test]
fn two_versions_a_project_pinned_clash_at_those_pins() {
    let library = TwoVersions::new().with_release_of("godot", &linking(&["coding@3.0"]), "1.0");
    let templates = [
        at_version(&library, "python", "1.0"),
        at_version(&library, "godot", "1.0"),
    ];

    let found = project_versions(library.library(), &templates).unwrap();

    let [shared] = found.clashes.as_slice() else {
        panic!("one pair of pins: {:?}", found.clashes)
    };
    assert_eq!(shared.replaced, library.pin("coding", "2.0"));
    assert_eq!(shared.used, library.pin("coding", "3.0"));
    assert_eq!(shared.entries.len(), 1);
}

// catches: a commit pin at a release's commit and a link to that version read as two layers, so
// one version warns against itself (4C fix r1, the last proposal).
#[test]
fn a_commit_pin_at_a_releases_commit_and_a_link_to_it_are_one_layer() {
    let library = TwoVersions::new().with_release_of("godot", &linking(&["coding@3.0"]), "1.0");
    let commit = library.release("coding", "3.0").commit;
    let templates = [
        applied("coding", TemplatePin::Commit(commit)),
        at_version(&library, "godot", "1.0"),
    ];

    let found = project_versions(library.library(), &templates).unwrap();

    assert_eq!(found.clashes, []);
}

fn clash(fragment: &str, replaced: &LayerPin, used: &LayerPin) -> Clash {
    Clash {
        template: "coding".to_string(),
        fragment: fragment.to_string(),
        target: fragment.to_uppercase(),
        used: used.clone(),
        replaced: replaced.clone(),
        removed_by: None,
    }
}

// catches: the warning printed once per entry, not once per pair of pins (main's decision, 4B).
#[test]
fn clashes_of_one_pair_of_pins_are_one_group_and_other_pairs_another() {
    let library = TwoVersions::new();
    let (two, three) = (library.pin("coding", "2.0"), library.pin("coding", "3.0"));
    let commit = LayerPin::Commit("abcd".to_string());

    let groups = group(vec![
        clash("a", &two, &three),
        clash("b", &two, &commit),
        clash("c", &two, &three),
    ]);

    let entries = |index: usize| -> Vec<String> {
        let each = |entry: &ClashEntry| entry.fragment.clone();
        groups[index].entries.iter().map(each).collect()
    };
    assert_eq!(
        (groups.len(), entries(0), entries(1)),
        (
            2,
            vec!["a".to_string(), "c".to_string()],
            vec!["b".to_string()]
        )
    );
}
