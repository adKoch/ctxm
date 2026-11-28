//! A recorded version pin whose release moved or is gone is refused by every update, the
//! template that moves included (REQ-010 §3, 4A's abuse case): the plan is refused before
//! anything is chosen, so there is nothing to write.

use super::pin_support::{only, Pinned};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::tests::pin_support::{repinned, version_pin};
use crate::history::{PinError, LOCK_PATH};
use crate::library::tests::version_support::version;
use crate::update::{UpdateError, UpdateScope, UpdateTo};

/// The scopes of `ctxm update`, `update a`, `update a@2.0` and `update b`, each with the
/// template its request names.
fn every_scope() -> [(&'static str, UpdateScope); 4] {
    [
        ("a", UpdateScope::Every),
        ("a", only(UpdateTo::Latest)),
        ("a", only(UpdateTo::Version(version("2.0")))),
        ("b", only(UpdateTo::Latest)),
    ]
}

fn refusal(library: &Pinned, project: &MemoryProject, request: (&str, UpdateScope)) -> PinError {
    let lock = project.text(LOCK_PATH);
    let (template, scope) = request;

    let error = library.plan(project, template, scope).unwrap_err();

    assert_eq!(project.text(LOCK_PATH), lock);
    let UpdateError::Pin(refused) = error else {
        panic!("{template}: not a pin refusal: {error:?}")
    };
    refused
}

// catches: an update that follows a tag moved since the project recorded it, moving the template
// on from the moved release and recording its new commit (4C inspection r1, finding 1).
#[test]
fn a_version_whose_release_moved_is_refused_by_every_update() {
    let library = Pinned::new();
    let project = repinned(library.applied(), "a", library.release_pin("2.0", 0));

    for request in every_scope() {
        let name = format!("{request:?}");

        let error = refusal(&library, &project, request);

        assert!(matches!(error, PinError::Moved { .. }), "{name}: {error:?}");
        let message = error.to_string();
        let both = [&library.commits[0], &library.commits[1]];
        assert!(
            both.iter().all(|c| message.contains(c.as_str())),
            "{name}: {message}"
        );
    }
}

// catches: an update that moves a template whose recorded release was deleted to the latest one
// left, an older version, with no downgrade mark (4C inspection r1, finding 1).
#[test]
fn a_version_whose_release_is_gone_is_refused_by_every_update() {
    let library = Pinned::new();
    let gone = version_pin("3.0", &library.commits[2]);
    let project = repinned(library.applied(), "a", gone);

    for request in every_scope() {
        let name = format!("{request:?}");

        let error = refusal(&library, &project, request);

        assert!(matches!(error, PinError::Gone(_)), "{name}: {error:?}");
        assert!(
            error.to_string().contains(&library.commits[2]),
            "{name}: {error}"
        );
    }
}
