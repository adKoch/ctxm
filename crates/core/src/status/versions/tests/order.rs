//! The order of a template's older links: by linked template, then the version nearest the
//! latest first, each once.

use super::at_version;
use crate::library::tests::two_versions_support::{linking, TwoVersions};
use crate::library::tests::version_support::version;
use crate::status::versions::{project_versions, ProjectWarning};

fn links_older(linked: &str, links: &str, latest: &str) -> ProjectWarning {
    ProjectWarning::LinksOlder {
        template: "multi".to_string(),
        linked: linked.to_string(),
        links: version(links),
        latest: version(latest),
    }
}

// catches: older links warned in link order or once per link, so the nearest version is buried
// and a repeated link is warned twice.
#[test]
fn older_links_come_by_linked_template_nearest_the_latest_first_each_once() {
    let links = linking(&["python@1.0", "coding@2.0", "python@1.1", "coding@2.0"]);
    let library = TwoVersions::new().with_release_of("multi", &links, "1.0");
    let templates = [at_version(&library, "multi", "1.0")];

    let found = project_versions(library.library(), &templates).unwrap();

    let expected = [
        links_older("coding", "2.0", "3.0"),
        links_older("python", "1.1", "1.2"),
        links_older("python", "1.0", "1.2"),
    ];
    assert_eq!(found.warnings, expected);
}
