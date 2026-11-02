//! What `template new` and `template add` print once the commit is made: for people a sentence,
//! for scripts the `added`, `mark` and `stored` records (`docs/cli.md`). The added entry's code
//! marks are the core's, worded as an apply's review words them (ADR-008 §2).

use ctxm_core::apply::CodeRisk;
use ctxm_core::library::{escaped, AuthorPlan, Item, PlannedEntry};

use crate::error::CliError;
use crate::output::Output;

/// Where the mark under the added file starts, as in an apply's review.
const INDENT: &str = "           ";

/// The entry `template add` appended to the template, as the plan stores it.
pub struct Added<'a> {
    pub template: &'a str,
    pub fragment: &'a str,
    pub target: &'a str,
    pub merge_type: &'a str,
    pub render: bool,
    pub executable: bool,
    pub risks: &'a [CodeRisk],
}

impl<'a> Added<'a> {
    /// The plan's last entry, the one `template add` appends; `executable` is the named file's bit.
    pub fn last_of(plan: &'a AuthorPlan, executable: bool) -> Self {
        let Some(PlannedEntry {
            item: Item::Fragment(item),
            risks,
        }) = plan.entries.last()
        else {
            unreachable!("template add appends a file entry");
        };
        Self {
            template: &plan.template,
            fragment: &item.fragment,
            target: &item.target,
            merge_type: item.merge_type.as_deref().unwrap_or("default"),
            render: item.render,
            executable,
            risks,
        }
    }
}

pub fn print_created(plan: &AuthorPlan, commit: &str, output: &Output) -> Result<(), CliError> {
    if output.is_porcelain() {
        return output.line(&stored_record(&plan.template, "created", commit));
    }
    output.line(&format!(
        "Created template {} at commit {}.",
        escaped(&plan.template),
        escaped(commit)
    ))
}

pub fn print_added(added: &Added, commit: &str, output: &Output) -> Result<(), CliError> {
    let lines = if output.is_porcelain() {
        added_records(added, commit)
    } else {
        added_lines(added, commit, output)
    };
    lines.iter().try_for_each(|line| output.line(line))
}

/// `added <fragment> <target> <merge-type> <rendered|plain> <executable|plain>`, a
/// `mark <target> <reason>` per reason it can run code, then `stored`.
fn added_records(added: &Added, commit: &str) -> Vec<String> {
    let rendering = if added.render { "rendered" } else { "plain" };
    let mode = if added.executable {
        "executable"
    } else {
        "plain"
    };
    let fields = [
        added.fragment,
        added.target,
        added.merge_type,
        rendering,
        mode,
    ];
    let mut lines = vec![record("added", &fields)];
    let marks = added.risks.iter();
    lines.extend(marks.map(|risk| record("mark", &[added.target, risk.name()])));
    lines.push(stored_record(added.template, "changed", commit));
    lines
}

fn added_lines(added: &Added, commit: &str, output: &Output) -> Vec<String> {
    let mut lines = vec![added_summary(added)];
    if !added.risks.is_empty() {
        let reasons: Vec<String> = added.risks.iter().map(ToString::to_string).collect();
        let mark = format!("{INDENT}!! CAN RUN CODE: {}", reasons.join("; "));
        let style = output.stdout_style();
        lines.push(style.red(&style.bold(&mark)));
    }
    lines.push(format!(
        "Changed template {} at commit {}.",
        escaped(added.template),
        escaped(commit)
    ));
    lines
}

/// `add        CLAUDE.md (markdown-merge, rendered, EXECUTABLE) from notes/CLAUDE.md`
fn added_summary(added: &Added) -> String {
    let mut details = escaped(added.merge_type);
    if added.render {
        details.push_str(", rendered");
    }
    if added.executable {
        details.push_str(", EXECUTABLE");
    }
    format!(
        "add        {} ({details}) from {}",
        escaped(added.target),
        escaped(added.fragment)
    )
}

/// `stored <template> <created|changed> <commit>`: the library commit that holds the step.
fn stored_record(template: &str, step: &str, commit: &str) -> String {
    record("stored", &[template, step, commit])
}

/// The porcelain grammar of `crate::porcelain`: the kind, then each field escaped, tab-separated.
fn record(kind: &str, fields: &[&str]) -> String {
    let escaped_fields = fields.iter().map(|field| escaped(field));
    std::iter::once(kind.to_string())
        .chain(escaped_fields)
        .collect::<Vec<_>>()
        .join("\t")
}

#[cfg(test)]
mod tests;
