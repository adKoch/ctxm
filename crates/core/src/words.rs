//! The fixed words of classifying fields, which both adapters print: the CLI's porcelain records
//! (`docs/cli.md`) and the API's enums (`docs/api/openapi.yaml`). Each comes from a `match`, never
//! from a `Display` sentence, so rewording a message never changes a word (TSK-037). A new word
//! goes into `docs/cli.md` and `docs/api/openapi.yaml` too. The words of a plan's clash warning
//! are in `words/clash.rs`, those of the other warnings in `words/warning.rs`.
//!
//! An enum whose words a test compares with the contract has its `name` written inside
//! `fixed_words!` (`words/fixed_words.rs`), which lists them as `WORDS`; the server's contract
//! test `words.rs` compares that list with the contract's enum and the web type. The marks are
//! older: they keep `CodeRisk::ALL` and the test of it in `words/tests.rs`.

mod clash;
mod fixed_words;
mod warning;

use crate::apply::{ChangeKind, CodeRisk};
use crate::library::{PresetSource, ReleaseChange};
use crate::status::FileState;
use crate::unapply::{KeptReason, UnapplyChange};
use crate::update::{Downgrade, UpdateChange};

use fixed_words::fixed_words;

pub use clash::{clash_state_words, pin_words};

impl ChangeKind {
    /// `create`, `modify`, `unchanged` or `skip`: the same word in the review and in porcelain.
    pub fn name(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Modify => "modify",
            Self::Unchanged => "unchanged",
            Self::Skip => "skip",
        }
    }
}

fixed_words! {
    impl UpdateChange {
        /// An apply's words, and `drop` and `keep` for a file the template no longer has.
        pub fn name(self) -> &'static str {
            match self {
                Self::Create => "create",
                Self::Modify => "modify",
                Self::Unchanged => "unchanged",
                Self::Skip => "skip",
                Self::Drop => "drop",
                Self::Keep => "keep",
            }
        }
    }
}

impl UnapplyChange {
    /// `restore`, `remove`, `unchanged` or `keep`: what an unapply does to a file.
    pub fn name(self) -> &'static str {
        match self {
            Self::Restore => "restore",
            Self::Remove => "remove",
            Self::Unchanged => "unchanged",
            Self::Keep(_) => "keep",
        }
    }
}

impl KeptReason {
    /// Why an unapply keeps a file as it is.
    pub fn name(self) -> &'static str {
        match self {
            Self::Conflict => "conflict",
            Self::Deleted => "deleted",
            Self::CreatedAndEdited => "created-and-edited",
        }
    }
}

impl CodeRisk {
    /// Every risk, so the words a mark can carry are listed (`mark_words`).
    pub const ALL: [CodeRisk; 6] = [
        Self::Executable,
        Self::Envrc,
        Self::McpServers,
        Self::ClaudeSettings,
        Self::Script,
        Self::GitFolder,
    ];

    /// Why a file can run code: a `mark` record in porcelain, a mark in the API.
    pub fn name(self) -> &'static str {
        match self {
            Self::Executable => "executable",
            Self::Envrc => "envrc",
            Self::McpServers => "mcp-servers",
            Self::ClaudeSettings => "claude-settings",
            Self::Script => "script",
            Self::GitFolder => "git-folder",
        }
    }
}

fixed_words! {
    impl PresetSource {
        /// Where a preset is defined: `library` or `template`.
        pub fn name(self) -> &'static str {
            match self {
                Self::Library => "library",
                Self::Template => "template",
            }
        }
    }
}

fixed_words! {
    impl FileState {
        /// The state's word in output and porcelain records.
        pub fn name(&self) -> &'static str {
            match self {
                Self::Conflicted => "conflicted",
                Self::Unchanged => "unchanged",
                Self::Modified => "modified",
                Self::Missing => "missing",
                Self::Unreadable(_) => "unreadable",
            }
        }
    }
}

impl ReleaseChange {
    /// What a release does to a file of the template: an apply's `create` and `modify`, and an
    /// unapply's `remove`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Modify => "modify",
            Self::Remove => "remove",
        }
    }
}

impl Downgrade {
    /// The mark a plan puts on a template line moved to an older version: `downgrade`.
    pub fn name(&self) -> &'static str {
        "downgrade"
    }
}

/// Every word of the API's `Mark`: a file's code risks (`downgrade` is porcelain only, `docs/cli.md`). The
/// test comparing them with the contract and the web types reads this list.
pub fn mark_words() -> Vec<&'static str> {
    CodeRisk::ALL.iter().map(|risk| risk.name()).collect()
}

#[cfg(test)]
mod tests;
