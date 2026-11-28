//! REQ-010 A1.3, D8: a template added to a project at its pin leaves the others at theirs, and a
//! version pin the project holds whose release moved refuses the add.

use super::pinned::{after, applying, pin_of};
use crate::apply::{ApplyError, Applying};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::tests::pin_support::{repinned, version_pin};
use crate::history::{PinError, ProjectFiles};
use crate::library::tests::pinned_templates_support::PinnedTemplates;
use crate::library::tests::version_support::version;
use crate::update::UpdateTo;

/// A project with `coding` applied at 2.0, its first release.
fn coding_at_2_0(library: &PinnedTemplates) -> MemoryProject {
    let mut project = MemoryProject::default();
    let to = UpdateTo::Version(version("2.0"));
    let Applying::First(first) = applying(library, &project, "coding", to).unwrap() else {
        panic!("coding was not the first template");
    };
    project.write_all(first.write_plan()).unwrap();
    project
}

// catches: adding a template that moves the templates the project has to the library as it is
// now, in their pins or in the files they write.
#[test]
fn a_template_added_keeps_the_pins_the_others_have_and_their_files() {
    let library = PinnedTemplates::new();
    let project = coding_at_2_0(&library);

    let plan = applying(&library, &project, "nix", UpdateTo::Latest).unwrap();

    let (history, coding) = after(plan, "coding.txt");
    assert_eq!(coding, "v1");
    assert_eq!(
        pin_of(&history, "coding"),
        &version_pin("2.0", &library.commits[0])
    );
    assert_eq!(
        pin_of(&history, "nix"),
        &version_pin("1.0", &library.commits[0])
    );
}

// catches: a template added beside a version pin whose release moved since the project recorded
// it, so the other template is read at a commit its version never named.
#[test]
fn a_template_added_beside_a_version_whose_release_moved_is_refused() {
    let library = PinnedTemplates::new();
    let moved = version_pin("2.0", &library.commits[1]);
    let project = repinned(coding_at_2_0(&library), "coding", moved);

    let refused = applying(&library, &project, "nix", UpdateTo::Latest).unwrap_err();

    let ApplyError::Pin(error) = refused else {
        panic!("not refused as a moved release: {refused}");
    };
    assert!(matches!(*error, PinError::Moved { .. }), "{error}");
}
