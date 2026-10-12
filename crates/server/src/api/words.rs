//! The fixed words of classifying fields: the CLI's porcelain words (`docs/cli.md`), which the
//! contract's enums list. Each comes from a `match`, never from a `Display` sentence. The CLI
//! keeps the same table in `crates/cli/src/porcelain/words.rs`; a new word goes into both and
//! into `docs/api/openapi.yaml`.

use ctxm_core::apply::{ChangeKind, CodeRisk};
use ctxm_core::handler::{ContentProblem, ContentSource, Warning, WarningKind};
use ctxm_core::update::UpdateChange;

/// `create`, `modify`, `unchanged` or `skip`.
pub fn change_name(change: ChangeKind) -> &'static str {
    match change {
        ChangeKind::Create => "create",
        ChangeKind::Modify => "modify",
        ChangeKind::Unchanged => "unchanged",
        ChangeKind::Skip => "skip",
    }
}

/// An apply's words, and `drop` and `keep` for a file the template no longer has.
pub fn update_change_name(change: UpdateChange) -> &'static str {
    match change {
        UpdateChange::Create => "create",
        UpdateChange::Modify => "modify",
        UpdateChange::Unchanged => "unchanged",
        UpdateChange::Skip => "skip",
        UpdateChange::Drop => "drop",
        UpdateChange::Keep => "keep",
    }
}

pub fn risk_names(risks: &[CodeRisk]) -> Vec<&'static str> {
    risks.iter().map(|risk| risk_name(*risk)).collect()
}

fn risk_name(risk: CodeRisk) -> &'static str {
    match risk {
        CodeRisk::Executable => "executable",
        CodeRisk::Envrc => "envrc",
        CodeRisk::McpServers => "mcp-servers",
        CodeRisk::ClaudeSettings => "claude-settings",
        CodeRisk::Script => "script",
        CodeRisk::GitFolder => "git-folder",
    }
}

pub fn warning_names(warnings: &[Warning]) -> Vec<&'static str> {
    warnings
        .iter()
        .map(|warning| warning_name(&warning.kind))
        .collect()
}

fn warning_name(kind: &WarningKind) -> &'static str {
    match kind {
        WarningKind::SkippedExisting => "exists",
        WarningKind::SkippedWithoutMergeType => "no-merge-type",
        WarningKind::Unreadable { source, problem } => match (source, problem) {
            (ContentSource::Existing, ContentProblem::InvalidToml) => "existing-invalid-toml",
            (ContentSource::Existing, ContentProblem::NotUtf8Text) => "existing-not-utf8",
            (ContentSource::Fragment, ContentProblem::InvalidToml) => "fragment-invalid-toml",
            (ContentSource::Fragment, ContentProblem::NotUtf8Text) => "fragment-not-utf8",
        },
    }
}
