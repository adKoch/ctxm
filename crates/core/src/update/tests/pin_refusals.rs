//! What an update to a pin refuses, and what is read at the pins of a template taken out: a plan
//! that is refused changes nothing, as no plan writes.

use super::pin_support::{only, Pinned};
use super::{file, text};
use crate::history::tests::pin_support::{repinned, version_pin};
use crate::history::{PinError, TemplatePin};
use crate::library::tests::version_support::version;
use crate::unapply::{plan_unapplying, TakeOut, Unapplying};
use crate::update::{UpdateChange, UpdateError, UpdateTo};

// catches: a version the template has no release of that is planned as another, or as the
// library as it is now.
#[test]
fn a_version_the_template_has_no_release_of_is_refused() {
    let library = Pinned::new();
    let project = library.applied();

    let error = library
        .plan(&project, "a", only(UpdateTo::Version(version("3.0"))))
        .unwrap_err();

    assert!(matches!(error, UpdateError::Plan(_)), "{error}");
    assert!(error.to_string().contains("a@3.0"), "{error}");
}

// catches: a branch, a tag, a revision or a commit the library does not hold that is pinned,
// so the pin could move.
#[test]
fn a_commit_that_is_no_commit_of_the_library_is_refused() {
    let library = Pinned::new();
    let project = library.applied();

    for hostile in ["main", "HEAD~1", "a@1.0", "c0de", "ffffffff", ""] {
        let to = only(UpdateTo::Commit(hostile.to_string()));

        let error = library.plan(&project, "a", to).unwrap_err();

        let is_refused = matches!(
            &error,
            UpdateError::UnknownCommit(_) | UpdateError::Commit(_)
        );
        assert!(is_refused, "{hostile}: {error:?}");
    }
}

// catches: a template left where it is whose release now names another commit, read as the
// moved release (REQ-010 §3).
#[test]
fn a_template_left_whose_release_moved_is_refused() {
    let library = Pinned::new();
    let project = repinned(library.applied(), "a", library.release_pin("1.0", 1));

    let error = library
        .plan(&project, "b", only(UpdateTo::Latest))
        .unwrap_err();

    assert!(
        matches!(error, UpdateError::Pin(PinError::Moved { .. })),
        "{error:?}"
    );
}

// catches: an unreleased template of the project that is not read at its pin once another
// template is taken out (4A's inspection, nit 1).
#[test]
fn a_template_left_after_taking_one_out_is_read_at_its_own_pin() {
    let library = Pinned::new();
    let current = TemplatePin::Commit(library.commits[2].clone());
    let project = repinned(library.applied(), "b", current);
    let request = TakeOut {
        template: "a",
        project: &super::builtins(),
    };

    let planned = plan_unapplying(library.library(), &project, &request).unwrap();

    let Unapplying::Others(plan) = planned else {
        panic!("planned as the last template")
    };
    assert_eq!(file(&plan, "c.txt").change, UpdateChange::Unchanged);
    assert_eq!(text(file(&plan, "b.txt").content.as_ref()), "b3");
}

// catches: a version pin that is not kept when a template is taken out, read as the commit.
#[test]
fn a_version_pin_left_after_taking_one_out_is_read_at_its_release() {
    let library = Pinned::new();
    let pinned = version_pin("1.0", &library.commits[0]);
    let project = repinned(library.applied(), "a", pinned.clone());
    let request = TakeOut {
        template: "c",
        project: &super::builtins(),
    };

    let planned = plan_unapplying(library.library_at_first(), &project, &request).unwrap();

    let Unapplying::Others(plan) = planned else {
        panic!("planned as the last template")
    };
    assert_eq!(plan.history().templates[0].pin, pinned);
    assert_eq!(file(&plan, "a.txt").change, UpdateChange::Unchanged);
}
