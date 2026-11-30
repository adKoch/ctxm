//! The fixed words of a plan's clash warning: how a clash names a pin, and whether a plan's
//! clashes were read. Each list is read from the arms of its `name` (`fixed_words!`), so the list
//! a test compares with the contract and the web types cannot miss a word the core prints.

use super::fixed_words;
use crate::library::{LayerPin, PlanClashes};

fixed_words! {
    impl LayerPin {
        /// How a `clash` record names a pin: `version`, `commit`, or `now` (the library as opened).
        pub fn name(&self) -> &'static str {
            match self {
                Self::Version(_) => "version",
                Self::Commit(_) => "commit",
                Self::Now => "now",
            }
        }
    }
}

fixed_words! {
    impl PlanClashes {
        /// Whether a plan's clashes were read: `read`, or `unread` when the store could not
        /// answer, which is never "no clash".
        pub fn name(&self) -> &'static str {
            match self {
                Self::Read(_) => "read",
                Self::Unread(_) => "unread",
            }
        }
    }
}

/// Every word a clash names a pin by (the `kind` consts of the API's `ClashPin` variants). The
/// test comparing them with the contract and the web types reads this list.
pub fn pin_words() -> Vec<&'static str> {
    LayerPin::WORDS.to_vec()
}

/// Every word of a plan's clash state (the API's `PlanClashes` tag), for the same test.
pub fn clash_state_words() -> Vec<&'static str> {
    PlanClashes::WORDS.to_vec()
}

#[cfg(test)]
mod tests;
