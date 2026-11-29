//! The versions port (REQ-010): which versions of a template are released, the library as it
//! was at one of them or at a commit, and the storing of a new release. `ReleaseStore` and
//! `ReleaseWriter` sit beside the ports `LibraryStore` and `LibraryWriter`, for the same
//! adapter to implement. The version model (`version.rs`) stays pure: a release's commit and
//! release time reach the core only through this port.
//! The page: `wiki/pages/core/library/versions/port/README.md`.

mod all;
mod commit_pin;
mod listed_once;
mod listing;
mod store;
mod template_name;
mod unfinished;
mod writer;

use super::version::{ReleaseRank, ReleaseTime, Version};

pub use all::AllReleases;
pub(crate) use commit_pin::PinOpenError;
pub use commit_pin::{CommitPin, CommitPinRefusal, CommitProblem, PinOrigin};
pub(crate) use listed_once::read_listed_once;
pub(crate) use listing::{find_release, full_commit_id, open_commit_pinned};
pub use listing::{open_release, open_version, Releases};
pub use store::{LibraryAtCommit, OpenCommitError, ReleaseStore};
pub use template_name::TemplateName;
pub use unfinished::{LeftBehind, Unfinished};
pub(crate) use writer::already_released;
pub use writer::{NameRefusal, NewRelease, ReleaseError, ReleaseWriter};

/// One released version of a template: the version, the commit that released it, and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    /// The full id of the library commit the release marks. A project records it beside the
    /// version, so a release that names another commit later shows as moved.
    pub commit: String,
    pub released_at: ReleaseTime,
}

impl Release {
    /// Where the release stands among the releases of its template: the smallest rank is the
    /// latest.
    pub fn rank(&self) -> ReleaseRank {
        ReleaseRank::of(&self.version, self.released_at)
    }
}
