//! What an update to a pin refuses, and what is read at the pins of a template taken out: a plan
//! that is refused changes nothing, as no plan writes.

use super::pin_support::{only, Pinned};
use super::{file, text};
use crate::apply::ApplyError;
use crate::history::tests::pin_support::repinned;
use crate::history::{PinError, TemplatePin};
use crate::library::tests::memory_library::SHARED_PREFIX;
use crate::library::tests::version_support::version;
use crate::library::{CommitPin, CommitPinRefusal, CommitProblem, LibraryError, PinOrigin};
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
// so the pin could move, or refused as another refusal than "no such commit".
#[test]
fn a_commit_that_is_no_commit_of_the_library_is_refused() {
    let library = Pinned::new();
    let project = library.applied();

    for hostile in ["main", "HEAD~1", "a@1.0", "ffffffff", ""] {
        let to = only(UpdateTo::Commit(hostile.to_string()));

        let error = library.plan(&project, "a", to).unwrap_err();

        let unknown = asked("a", hostile).refused(CommitProblem::NotHeld);
        assert_eq!(error, refused_by_plan(unknown));
    }
}

fn refused_by_plan(refusal: CommitPinRefusal) -> UpdateError {
    UpdateError::Plan(ApplyError::Library(LibraryError::CommitPin(refusal)))
}

fn asked<'a>(template: &'a str, commit: &'a str) -> CommitPin<'a> {
    CommitPin {
        template,
        commit,
        origin: PinOrigin::Asked,
    }
}

// catches: an abbreviation that fits several commits pinned to one of them, or refused as no
// commit at all, so the owner is not told to give more digits.
#[test]
fn an_abbreviation_that_fits_several_commits_is_refused_as_ambiguous() {
    let library = Pinned::new();
    let to = only(UpdateTo::Commit(SHARED_PREFIX.to_string()));

    let error = library.plan(&library.applied(), "a", to).unwrap_err();

    let ambiguous = asked("a", SHARED_PREFIX).refused(CommitProblem::Ambiguous);
    assert_eq!(error, refused_by_plan(ambiguous));
}

// catches: the recorded pin of a template that stays, a commit the library does not hold or
// digits several commits share, refused without the template, so the user cannot tell which
// pin of the project to mend (4Kd inspection r1, finding 1).
#[test]
fn a_recorded_pin_of_a_template_that_stays_is_refused_naming_that_template() {
    let library = Pinned::new();
    for (pin, problem) in [
        ("ffffffff", CommitProblem::NotHeld),
        (SHARED_PREFIX, CommitProblem::Ambiguous),
    ] {
        let project = repinned(library.applied(), "b", TemplatePin::Commit(pin.to_string()));

        let error = library
            .plan(&project, "a", only(UpdateTo::Latest))
            .unwrap_err();

        let recorded = CommitPin {
            template: "b",
            commit: pin,
            origin: PinOrigin::Recorded,
        };
        assert_eq!(error.to_string(), recorded.refused(problem).to_string());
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
    let project_builtins = super::builtins();
    let request = TakeOut::plain("a", &project_builtins);

    let planned = plan_unapplying(library.library(), &project, &request).unwrap();

    let Unapplying::Others(plan) = planned else {
        panic!("planned as the last template")
    };
    assert_eq!(file(&plan, "c.txt").change, UpdateChange::Unchanged);
    assert_eq!(text(file(&plan, "b.txt").content.as_ref()), "b3");
}

// catches: a version pin left after a template is taken out that is not kept, or is read at the
// pin of the first template left (the commit the library is opened at) instead of its release,
// as it is when it is not the first (4C inspection r1, nit 3).
#[test]
fn a_version_pin_left_after_taking_one_out_is_read_at_its_release() {
    let library = Pinned::new();
    let to_second = only(UpdateTo::Version(version("2.0")));
    let project = library.updated(library.applied_in(["b", "a", "c"]), "a", to_second);
    let project_builtins = super::builtins();
    let request = TakeOut::plain("c", &project_builtins);

    let planned = plan_unapplying(library.library_at_first(), &project, &request).unwrap();

    let Unapplying::Others(plan) = planned else {
        panic!("planned as the last template")
    };
    let a = &plan.history().templates[1];
    assert_eq!(
        (a.name.as_str(), &a.pin),
        ("a", &library.release_pin("2.0", 1))
    );
    assert_eq!(file(&plan, "a.txt").change, UpdateChange::Unchanged);
    assert_eq!(text(file(&plan, "a.txt").content.as_ref()), "a2");
}
