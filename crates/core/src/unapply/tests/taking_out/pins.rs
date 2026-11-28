//! A template taken out of several while another is pinned to a version (REQ-010 §2.6): the
//! templates left keep the pins they had, and one whose release no longer names the recorded
//! commit is refused before anything is planned.

use super::others;
use super::setup::{builtins, library, with_a_and_b};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::tests::pin_support::{repinned, version_pin};
use crate::history::PinError;
use crate::library::tests::memory_library::MemoryLibrary;
use crate::library::Library;
use crate::unapply::{plan_unapplying, TakeOut, UnapplyError, Unapplying};

/// The releases: `a` 1.0, at the library's only commit, which holds what `library()` holds, as
/// the commit a caller opens does.
fn a_released() -> MemoryLibrary {
    MemoryLibrary::new(library()).with_release("a", "1.0", 100)
}

/// `a` and `b` applied, then `a` pinned to 1.0 at `commit`.
fn a_pinned_to_1_0(commit: &str) -> MemoryProject {
    repinned(with_a_and_b(), "a", version_pin("1.0", commit))
}

/// Takes `b` out, reading the content from `library()` and the releases from `releases`.
fn b_taken_out(
    project: &MemoryProject,
    releases: &MemoryLibrary,
) -> Result<Unapplying, UnapplyError> {
    let (content, project_builtins) = (library(), builtins());
    let request = TakeOut {
        template: "b",
        project: &project_builtins,
    };
    let library = Library {
        store: &content,
        releases,
    };
    plan_unapplying(library, project, &request)
}

/// catches: taking a template out turns the version pin of a template left into a commit pin,
/// so the project silently stops following its version.
#[test]
fn the_template_left_keeps_its_version_pin() {
    let releases = a_released();
    let project = a_pinned_to_1_0(&releases.commit());

    let plan = others(b_taken_out(&project, &releases).unwrap());

    let pins: Vec<_> = plan.history().templates.iter().map(|t| &t.pin).collect();
    assert_eq!(pins, [&version_pin("1.0", &releases.commit())]);
}

/// catches: the templates left are planned at a version pin whose release names another commit
/// now, reading a released version that changed.
#[test]
fn a_template_left_whose_release_moved_is_refused() {
    let project = a_pinned_to_1_0(&"abcd".repeat(10));

    let error = b_taken_out(&project, &a_released()).unwrap_err();

    let moved =
        matches!(&error, UnapplyError::Pin(PinError::Moved { pin, .. }) if pin.template == "a");
    assert!(moved, "{error:?}");
}
