//! A version pin whose release moved or is gone is refused before anything is read (REQ-010 §3).

use super::applied;
use crate::history::{PinError, TemplatePin};
use crate::library::tests::two_versions_support::TwoVersions;
use crate::library::tests::version_support::version;
use crate::status::versions::{project_versions, ProjectVersionsError};

fn refusal(library: &TwoVersions, version_text: &str, commit: String) -> ProjectVersionsError {
    let pin = TemplatePin::Version {
        version: version(version_text),
        commit,
    };
    project_versions(library.library(), &[applied("coding", pin)]).unwrap_err()
}

// catches: a version pin whose tag was moved read at the tag's new commit, so a released version
// seems to change under the project.
#[test]
fn a_version_pin_whose_release_moved_is_refused() {
    let library = TwoVersions::new();
    let elsewhere = library.release("coding", "3.0").commit;

    let refused = refusal(&library, "2.0", elsewhere);

    assert!(matches!(
        refused,
        ProjectVersionsError::Pin(PinError::Moved { .. })
    ));
}

// catches: a version pin whose tag was deleted refused as an unknown link, not as a pin gone.
#[test]
fn a_version_pin_whose_release_is_gone_is_refused() {
    let library = TwoVersions::new();
    let commit = library.release("coding", "2.0").commit;

    let refused = refusal(&library, "9.0", commit);

    assert!(matches!(
        refused,
        ProjectVersionsError::Pin(PinError::Gone(_))
    ));
}
