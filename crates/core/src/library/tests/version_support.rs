//! Test support for versions, shared by every test module that needs one.

use crate::library::Version;

/// A version the test knows is valid.
pub fn version(text: &str) -> Version {
    Version::parse(text).unwrap_or_else(|error| panic!("{error}"))
}
