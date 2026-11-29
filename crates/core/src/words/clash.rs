//! The fixed words of a plan's clash warning: how a clash names a pin, and whether a plan's
//! clashes were read. Each list is the one `name` reads its words from, so the list a test
//! compares with the contract and the web types cannot miss a word the core prints.

use crate::library::{LayerPin, PlanClashes};

impl LayerPin {
    /// Every word a pin can have. `name` reads each from its place here, so a new pin stops the
    /// build until it has a word, and a place past the end stops it until the list holds one.
    const WORDS: [&'static str; 3] = ["version", "commit", "now"];

    /// How a `clash` record names a pin: `version`, `commit`, or `now` (the library as opened).
    pub fn name(&self) -> &'static str {
        match self {
            Self::Version(_) => Self::WORDS[0],
            Self::Commit(_) => Self::WORDS[1],
            Self::Now => Self::WORDS[2],
        }
    }
}

impl PlanClashes {
    /// Every word of a plan's clash state, read by `name` as a pin's words are.
    const WORDS: [&'static str; 2] = ["read", "unread"];

    /// Whether a plan's clashes were read: `read`, or `unread` when the store could not answer,
    /// which is never "no clash".
    pub fn name(&self) -> &'static str {
        match self {
            Self::Read(_) => Self::WORDS[0],
            Self::Unread(_) => Self::WORDS[1],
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
