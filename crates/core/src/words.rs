//! The fixed words of classifying fields, which both adapters print: the CLI's porcelain records
//! (`docs/cli.md`) and the API's enums (`docs/api/openapi.yaml`). Each comes from a `match`, never
//! from a `Display` sentence, so rewording a message never changes a word (TSK-037). A new word
//! goes into `docs/cli.md` and `docs/api/openapi.yaml` too.

use crate::apply::{ChangeKind, CodeRisk};
use crate::handler::{ContentProblem, ContentSource, WarningKind};
use crate::library::{ChangeSinceLatest, LibraryWarning, ReleaseChange};
use crate::unapply::{KeptReason, UnapplyChange};
use crate::update::{Downgrade, UpdateChange};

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

impl WarningKind {
    /// The fixed word of a warning; the CLI's review prints the human sentence instead.
    pub fn name(&self) -> &'static str {
        match self {
            Self::SkippedExisting => "exists",
            Self::SkippedWithoutMergeType => "no-merge-type",
            Self::Unreadable { source, problem } => match (source, problem) {
                (ContentSource::Existing, ContentProblem::InvalidToml) => "existing-invalid-toml",
                (ContentSource::Existing, ContentProblem::InvalidJson) => "existing-invalid-json",
                (ContentSource::Existing, ContentProblem::NotUtf8Text) => "existing-not-utf8",
                (ContentSource::Fragment, ContentProblem::InvalidToml) => "fragment-invalid-toml",
                (ContentSource::Fragment, ContentProblem::InvalidJson) => "fragment-invalid-json",
                (ContentSource::Fragment, ContentProblem::NotUtf8Text) => "fragment-not-utf8",
            },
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
mod tests {
    use super::*;

    /// catches: a new `CodeRisk` left out of `ALL`, so its mark word is missing from the list the
    /// contract and the web types are compared with; the `match` stops building until it is added.
    #[test]
    fn every_code_risk_is_listed() {
        let known = [
            CodeRisk::Executable,
            CodeRisk::Envrc,
            CodeRisk::McpServers,
            CodeRisk::ClaudeSettings,
            CodeRisk::Script,
            CodeRisk::GitFolder,
        ];
        for risk in known {
            match risk {
                CodeRisk::Executable
                | CodeRisk::Envrc
                | CodeRisk::McpServers
                | CodeRisk::ClaudeSettings
                | CodeRisk::Script
                | CodeRisk::GitFolder => {}
            }
        }
        assert_eq!(CodeRisk::ALL, known);
    }
}
