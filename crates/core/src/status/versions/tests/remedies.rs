//! The remedy of a project's clash (REQ-010 d): a newer release of a template the project
//! lists, read in its place, is named only when it leaves no layer of the older version.

use super::at_version;
use crate::library::tests::two_versions_support::{linking, TwoVersions};
use crate::library::ClashGroup;
use crate::library::{Remedy, TemplateReference};
use crate::status::versions::project_versions;

fn reference(text: &str) -> TemplateReference {
    TemplateReference::parse(text).unwrap()
}

fn only_group(library: &TwoVersions, pins: &[(&str, &str)]) -> ClashGroup {
    let templates: Vec<_> = pins
        .iter()
        .map(|(template, text)| at_version(library, template, text))
        .collect();
    let found = project_versions(library.library(), &templates).unwrap();
    let [group] = found.clashes.as_slice() else {
        panic!("one pair of pins: {:?}", found.clashes)
    };
    group.clone()
}

// catches: the remedy trial never replacing a template the project lists, so a project's clash
// never names the newer release that would remove it (`python@1.1` links `coding@3.0` only).
#[test]
fn a_projects_clash_names_the_newer_release_of_the_template_it_lists() {
    let library = TwoVersions::new().with_release_of("godot", &linking(&["coding@3.0"]), "1.0");

    let group = only_group(&library, &[("python", "1.0"), ("godot", "1.0")]);

    let remedy = Remedy {
        release: reference("python@1.1"),
        links: reference("coding@3.0"),
    };
    assert_eq!(group.removed_by, Some(remedy));
}

// catches: a remedy named at a project's pins though every newer release of the linker links the
// older version again (`rust@1.1` links `coding@2.0` as `rust@1.0` does).
#[test]
fn a_projects_clash_names_no_remedy_when_every_newer_release_links_the_older_version() {
    let library = TwoVersions::new()
        .with_release_of("rust", &linking(&["coding@2.0"]), "1.0")
        .with_release_of("rust", &linking(&["coding@2.0"]), "1.1")
        .with_release_of("godot", &linking(&["coding@3.0"]), "1.0");

    let group = only_group(&library, &[("rust", "1.0"), ("godot", "1.0")]);

    assert_eq!(group.removed_by, None);
}

// catches: links inside a listed pinned release counted as places the project can change, so a
// remedy is named for `python@1.0` though `tools@1.0` still links `python@1.0`, which links the
// older `coding@2.0` (4G inspection r2, nit 1: this is the case where the trial runs).
#[test]
fn a_projects_clash_names_no_remedy_when_a_listed_release_links_the_older_one_again() {
    let library = TwoVersions::new()
        .with_release_of("tools", &linking(&["python@1.0"]), "1.0")
        .with_release_of("godot", &linking(&["coding@3.0"]), "1.0");

    let pins = [("python", "1.0"), ("tools", "1.0"), ("godot", "1.0")];
    let group = only_group(&library, &pins);

    assert_eq!(group.removed_by, None);
}
