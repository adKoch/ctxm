//! The order of one template's releases (REQ-010 A1.2, decided a and c): by numbers, highest
//! first, then by release time, newest first. The first in this order is the latest; every list
//! and status message uses it.

use std::cmp::Reverse;

use super::Version;

/// When a version was released, in seconds since the Unix epoch, as the release's tag records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReleaseTime(i64);

impl ReleaseTime {
    /// The time a store read from a release's tag: the core has no clock of its own.
    pub fn from_unix_seconds(seconds: i64) -> Self {
        Self(seconds)
    }

    /// For the adapter that writes the time into a tag, and for showing it.
    pub fn unix_seconds(self) -> i64 {
        self.0
    }
}

/// Where a release stands among the releases of its template. Sorting by it gives the order:
/// the smallest rank is the latest release, and a greater rank is an older one.
///
/// The fields are compared in the order written here. The last one only settles two releases
/// with equal numbers made in the same second, so the order never depends on how a store lists
/// its tags: the later text comes first (`2.1-b` before `2.1-a`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReleaseRank {
    numbers: Reverse<[u32; 3]>,
    released_at: Reverse<ReleaseTime>,
    text: Reverse<String>,
}

impl ReleaseRank {
    /// The rank of a version released at that time. Only ranks of one template's releases
    /// are worth comparing.
    pub fn of(version: &Version, released_at: ReleaseTime) -> Self {
        Self {
            numbers: Reverse(version.numbers()),
            released_at: Reverse(released_at),
            text: Reverse(version.to_string()),
        }
    }
}
