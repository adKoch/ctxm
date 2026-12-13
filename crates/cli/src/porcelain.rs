//! The `--porcelain` line format (ADR-014), documented in `docs/cli.md`. One record per line,
//! fields separated by one tab, the first field naming the kind of record. Every field is
//! escaped (`ctxm_core::library::escaped`), so a tab or line break never occurs inside one. Later
//! commands add kinds of record; existing kinds keep their fields. `kept_unmanaged` tells a file
//! left behind, for the `no-longer-managed` record and for `KEPT_UNMANAGED`, the human wording
//! that `draft`, a draft's apply and `unapply --template` share.

mod authored;
mod draft;
mod mode;
mod plan;
mod projects;
mod release;
mod versions;

use ctxm_core::history::AppliedTemplate;
use ctxm_core::library::{escaped, FlatEntry, Flattened, PreviewEntry};
use ctxm_core::status::FileStatus;
use ctxm_core::update::UpdatePlan;

pub use authored::{added, stored, Added};
pub use draft::{
    draft_apply_plan, draft_dropped, draft_file, draft_line, draft_out, draft_preview, draft_setup,
    kept_unmanaged, kept_unmanaged_after, DraftLine, KEPT_UNMANAGED,
};
pub use mode::FileMode;
pub use plan::{
    apply_plan, conflict, marks, unapply_marks, unapply_plan, update_marks, update_plan,
};
pub use projects::{outcome, project, uncommitted, unknown_working_tree};
pub use release::{file_path, release, release_file, released, released_mode};
pub use versions::{clash, library_warning, plan_clashes, version_warning, versions};

use crate::location::LibraryLocation;

/// `library <origin> <path>`: which library was used and where its location came from.
pub fn library(location: &LibraryLocation) -> String {
    let path = location.path.to_string_lossy();
    record("library", &[location.origin.label(), &path])
}

/// `serving <address> <port> <token>`: where `ctxm serve` answers, the address with this start's
/// token in its fragment, and the port and the token alone for a script that calls the API.
pub fn serving(address: &str, port: u16, token: &str) -> String {
    record("serving", &[address, &port.to_string(), token])
}

/// `template <name>`: one template of the library, or the template `show` prints.
pub fn template(name: &str) -> String {
    record("template", &[name])
}

/// The records of `show`: its `template` line, then an `entry` per flattened entry in apply
/// order, then a `variable` per variable sorted by name.
#[cfg(test)]
pub fn flattened(flattened: &Flattened) -> Vec<String> {
    let mut lines = vec![template(&flattened.template)];
    lines.extend(flattened.entries.iter().map(entry));
    for (name, value) in &flattened.variables {
        lines.push(record("variable", &[name, value]));
    }
    lines
}

/// The records of `show` after format-2 target preview: rendered targets appear rendered, and
/// unrendered targets keep their raw expression in the existing `entry` target field.
pub fn preview_flattened(flattened: &Flattened, entries: &[PreviewEntry]) -> Vec<String> {
    let mut lines = vec![template(&flattened.template)];
    lines.extend(entries.iter().map(|item| entry(&item.entry)));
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

/// `applied <name> <source> <commit> [<version>]`: a template instance applied to the project,
/// with its pin (`status`). `<name>` is the canonical instance label (`template` or
/// `template(p1,p2)`). The version is the trailing field of a version pin and is absent for a
/// commit pin, so the record of a plain commit pin is the one 0.7 printed.
pub fn applied(template: &AppliedTemplate) -> String {
    let label = template.label();
    let version = template.pin.version().map(ToString::to_string);
    let mut fields = vec![label.as_str(), &template.source, template.pin.commit()];
    fields.extend(version.as_deref());
    record("applied", &fields)
}

/// `file <path> <state> <template> [<template>]...`: a managed file and how it compares with what
/// ctxm wrote (`status`); the state is `conflicted`, `unchanged`, `modified`, `missing` or
/// `unreadable`. The file's templates follow in the order they were applied: the first in the
/// field 0.6 had, the others in trailing fields (ADR-014), so a file of one template keeps its
/// record.
pub fn managed_file(status: &FileStatus) -> String {
    let file = &status.file;
    let mut fields = vec![
        file.path.as_str(),
        status.state.name(),
        file.first_template(),
    ];
    fields.extend(file.templates.iter().skip(1).map(String::as_str));
    record("file", &fields)
}

/// `resolved <path> <conflicted files left>`: a conflict marked done (`resolve`).
pub fn resolved(path: &str, conflicts_left: usize) -> String {
    record("resolved", &[path, &conflicts_left.to_string()])
}

/// The records of an update with nothing to do: an `up-to-date` record per template `moved`, a
/// `conflict` record per file still conflicted, once for all the project's templates, then the
/// `clash` records of the project as planned.
pub fn up_to_date_plan(plan: &UpdatePlan, moved: &[AppliedTemplate]) -> Vec<String> {
    let mut records: Vec<String> = moved.iter().map(up_to_date).collect();
    let conflicted = plan.files().iter().filter(|file| file.conflicted);
    records.extend(conflicted.map(|file| conflict(&file.path)));
    records.extend(plan_clashes(plan.clashes()));
    records
}

/// `up-to-date <name> <source> <commit>`: an update found nothing to change in the template
/// instance and wrote nothing.
pub fn up_to_date(template: &AppliedTemplate) -> String {
    let label = template.label();
    record(
        "up-to-date",
        &[&label, &template.source, template.pin.commit()],
    )
}

/// `unapplied <name> <source> <commit> <files of the template still managed> <removed|applied>`:
/// an unapply wrote its plan; `removed` when the instance left the project's history, `applied`
/// while it is still listed.
pub fn unapplied(template: &AppliedTemplate, left: &TemplateLeft) -> String {
    let label = template.label();
    let count = left.files.to_string();
    let state = if left.applied { "applied" } else { "removed" };
    record(
        "unapplied",
        &[
            &label,
            &template.source,
            template.pin.commit(),
            &count,
            state,
        ],
    )
}

/// What an unapply left of its template in the history.
pub struct TemplateLeft {
    /// The template's files still managed.
    pub files: usize,
    /// Whether the history still lists the template.
    pub applied: bool,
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
