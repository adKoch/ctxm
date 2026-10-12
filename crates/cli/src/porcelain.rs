//! The `--porcelain` line format (ADR-014), documented in `docs/cli.md`. One record per line,
//! fields separated by one tab, the first field naming the kind of record. Every field is
//! escaped (`ctxm_core::library::escaped`), so a tab or line break never occurs inside one. Later
//! commands add kinds of record; existing kinds keep their fields.

use ctxm_core::apply::{ApplyPlan, ChangeKind, CodeRisk, PlannedFile};
use ctxm_core::handler::{ContentProblem, ContentSource, WarningKind};
use ctxm_core::history::AppliedTemplate;
use ctxm_core::library::{escaped, FlatEntry, Flattened};
use ctxm_core::status::FileStatus;

use crate::location::LibraryLocation;

/// `library <origin> <path>`: which library was used and where its location came from.
pub fn library(location: &LibraryLocation) -> String {
    let path = location.path.to_string_lossy();
    record("library", &[location.origin.label(), &path])
}

/// `template <name>`: one template of the library, or the template `show` prints.
pub fn template(name: &str) -> String {
    record("template", &[name])
}

/// The records of `show`: its `template` line, then an `entry` per flattened entry in apply
/// order, then a `variable` per variable sorted by name.
pub fn flattened(flattened: &Flattened) -> Vec<String> {
    let mut lines = vec![template(&flattened.template)];
    lines.extend(flattened.entries.iter().map(entry));
    for (name, value) in &flattened.variables {
        lines.push(record("variable", &[name, value]));
    }
    lines
}

/// `entry <fragment> <target> <merge-type|default> <plain|rendered> <source>`
fn entry(entry: &FlatEntry) -> String {
    let merge_type = entry.merge_type.map_or("default", |kind| kind.name());
    let rendering = if entry.render { "rendered" } else { "plain" };
    let fields = [
        &entry.fragment,
        &entry.target,
        merge_type,
        rendering,
        &entry.source,
    ];
    record("entry", &fields)
}

/// `applied <name> <source> <commit>`: a template applied to the project, with its pin
/// (`status`).
pub fn applied(template: &AppliedTemplate) -> String {
    let fields = [&template.name, &template.source, &template.commit];
    record("applied", &fields.map(String::as_str))
}

/// `file <path> <state> <template>`: a managed file and how it compares with what ctxm wrote
/// (`status`); the state is `conflicted`, `unchanged`, `modified`, `missing` or `unreadable`.
pub fn managed_file(status: &FileStatus) -> String {
    let file = &status.file;
    record("file", &[&file.path, status.state.name(), &file.template])
}

/// `resolved <path> <conflicted files left>`: a conflict marked done (`resolve`).
pub fn resolved(path: &str, conflicts_left: usize) -> String {
    record("resolved", &[path, &conflicts_left.to_string()])
}

/// The records of an apply's review, in order: `plan <template> <source> <commit> <identifier>
/// <changes that can run code>`, then per file `change <path> <change> <merge-type|none>
/// <executable|plain>`, a `mark <path> <reason>` per reason a created or modified file can run
/// code, and a `warning <path> <kind>` per handler warning.
pub fn apply_plan(plan: &ApplyPlan, template: &AppliedTemplate) -> Vec<String> {
    let count = plan.code_running_changes().to_string();
    let fields = [
        template.name.as_str(),
        &template.source,
        &template.commit,
        plan.id(),
        &count,
    ];
    let mut lines = vec![record("plan", &fields)];
    lines.extend(plan.files().iter().flat_map(file_records));
    lines
}

fn file_records(file: &PlannedFile) -> Vec<String> {
    let path = file.path.as_str();
    let mut lines = vec![planned_change(file)];
    let marked = marks(file).iter();
    lines.extend(marked.map(|risk| record("mark", &[path, risk_name(*risk)])));
    let warned = file.warnings.iter();
    lines.extend(warned.map(|warning| record("warning", &[path, warning_name(&warning.kind)])));
    lines
}

fn planned_change(file: &PlannedFile) -> String {
    let merge_type = file.merge_type.map_or("none", |kind| kind.name());
    let mode = if file.executable {
        "executable"
    } else {
        "plain"
    };
    record(
        "change",
        &[&file.path, change_name(file.change), merge_type, mode],
    )
}

/// The reasons a file can run code that the review marks: only a file the apply creates or
/// modifies is marked, as `ApplyPlan::code_running_changes` counts.
pub fn marks(file: &PlannedFile) -> &[CodeRisk] {
    match file.change {
        ChangeKind::Create | ChangeKind::Modify => &file.risks,
        ChangeKind::Unchanged | ChangeKind::Skip => &[],
    }
}

/// `create`, `modify`, `unchanged` or `skip`: the same word in the review and in porcelain.
pub fn change_name(change: ChangeKind) -> &'static str {
    match change {
        ChangeKind::Create => "create",
        ChangeKind::Modify => "modify",
        ChangeKind::Unchanged => "unchanged",
        ChangeKind::Skip => "skip",
    }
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

/// The fixed word of a warning in porcelain; the review prints the human sentence instead.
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

fn record(kind: &str, fields: &[&str]) -> String {
    let mut line = kind.to_string();
    for field in fields {
        line.push('\t');
        line.push_str(&escaped(field));
    }
    line
}

#[cfg(test)]
mod tests;
