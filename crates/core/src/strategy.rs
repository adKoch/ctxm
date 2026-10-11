//! How a fragment is combined with an existing file (ADR-003).

use std::fmt;
use std::str::FromStr;

/// The strategies every handler may support. Markdown and TOML add `section-merge` and `key-merge`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy {
    Append,
    Prepend,
    Replace,
    SkipIfExists,
    SectionMerge,
}

const ALL: [Strategy; 5] = [
    Strategy::Append,
    Strategy::Prepend,
    Strategy::Replace,
    Strategy::SkipIfExists,
    Strategy::SectionMerge,
];

impl Strategy {
    pub fn name(self) -> &'static str {
        match self {
            Strategy::Append => "append",
            Strategy::Prepend => "prepend",
            Strategy::Replace => "replace",
            Strategy::SkipIfExists => "skip-if-exists",
            Strategy::SectionMerge => "section-merge",
        }
    }
}

impl fmt::Display for Strategy {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

impl FromStr for Strategy {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, String> {
        ALL.into_iter()
            .find(|strategy| strategy.name() == name)
            .ok_or_else(|| format!("unknown strategy `{name}`"))
    }
}
