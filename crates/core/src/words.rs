//! The fixed words of classifying fields, which both adapters print: the CLI's porcelain records
//! (`docs/cli.md`) and the API's enums (`docs/api/openapi.yaml`). Each comes from a `match`, never
//! from a `Display` sentence, so rewording a message never changes a word (TSK-037). A new word
//! goes into `docs/cli.md` and `docs/api/openapi.yaml` too. The words of a plan's clash warning
//! are in `words/clash.rs`.
//!
//! An enum whose words a test compares with the contract has its `name` written inside
//! `fixed_words!` (`words/fixed_words.rs`), which lists them as `WORDS`; the server's contract
//! test `words.rs` compares that list with the contract's enum and the web type. The marks are
//! older: they keep `CodeRisk::ALL` and the test of it in `words/tests.rs`.

mod clash;
mod fixed_words;

use crate::apply::{ChangeKind, CodeRisk};
use crate::handler::{ContentProblem, ContentSource, WarningKind};
use crate::library::{ChangeSinceLatest, LibraryWarning, ReleaseChange};
use crate::status::ProjectWarning;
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
    impl WarningKind {
        /// The fixed word of a warning; the CLI's review prints the human sentence instead.
        // Over 20 lines: one arm per word, so `WORDS` can be read from the arms.
        pub fn name(&self) -> &'static str {
            match self {
                Self::SkippedExisting => "exists",
                Self::SkippedWithoutMergeType => "no-merge-type",
                Self::Unreadable {
                    source: ContentSource::Existing,
                    problem: ContentProblem::InvalidToml,
                } => "existing-invalid-toml",
                Self::Unreadable {
                    source: ContentSource::Existing,
                    problem: ContentProblem::InvalidJson,
                } => "existing-invalid-json",
                Self::Unreadable {
                    source: ContentSource::Existing,
                    problem: ContentProblem::NotUtf8Text,
                } => "existing-not-utf8",
                Self::Unreadable {
                    source: ContentSource::Fragment,
                    problem: ContentProblem::InvalidToml,
                } => "fragment-invalid-toml",
                Self::Unreadable {
                    source: ContentSource::Fragment,
                    problem: ContentProblem::InvalidJson,
                } => "fragment-invalid-json",
                Self::Unreadable {
                    source: ContentSource::Fragment,
                    problem: ContentProblem::NotUtf8Text,
                } => "fragment-not-utf8",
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

impl LibraryWarning {
    /// What the library's status found: a `library-warning` record's classifying field.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Unreleased { .. } => "unreleased",
            Self::Unversioned { .. } => "unversioned",
            Self::LinksOlder { .. } => "links-older",
            Self::Unreadable { .. } => "unreadable",
        }
    }
}

impl ProjectWarning {
    /// What a project's version facts found: a `version-warning` record's classifying field.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Unreleased { .. } => "unreleased",
            Self::NewerVersion { .. } => "newer-version",
            Self::LinksOlder { .. } => "links-older",
        }
    }
}

impl ChangeSinceLatest {
    /// How an `unversioned` template differs from its latest version: the last field of its
    /// `library-warning` record.
    pub fn name(self) -> &'static str {
        match self {
            Self::Edited => "edited",
            Self::NewerLinks => "newer-links",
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
