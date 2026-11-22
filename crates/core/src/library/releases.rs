//! The versions port (REQ-010): which versions of a template are released, and the library as
//! it was at one of them or at a commit. `ReleaseStore` sits beside the read port
//! `LibraryStore`, for the same adapter to implement. The version model (`version.rs`) stays
//! pure: a release's commit and release time reach the core only through this port.
//! The page: `wiki/pages/core/library/versions/port/README.md`.

mod listing;
mod store;

use super::version::{ReleaseRank, ReleaseTime, Version};

pub use listing::{open_version, Releases};
pub use store::ReleaseStore;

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
