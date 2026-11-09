//! What `template new` and `template add` print once the commit is made: for people a sentence,
//! for scripts the `added`, `mark` and `stored` records (`crate::porcelain`, `docs/cli.md`). The
//! added entries' code marks are the core's, worded as an apply's review words them (ADR-008 §2).

use ctxm_core::library::{escaped, AuthorPlan, Item, PlannedEntry};

use crate::commands::apply::review::code_mark;
use crate::error::CliError;
use crate::output::Output;
use crate::porcelain;
pub use crate::porcelain::Added;

impl<'a> Added<'a> {
    /// The plan's last entries, the ones `template add` appends, one per executable bit given
    /// (each added file's, in order).
    pub fn appended(plan: &'a AuthorPlan, executables: &[bool]) -> Vec<Self> {
        let first = plan.entries.len() - executables.len();
        let entries = plan.entries[first..].iter().zip(executables);
        entries
            .map(|(entry, executable)| Self::of(&plan.template, entry, *executable))
            .collect()
    }

    fn of(template: &'a str, entry: &'a PlannedEntry, executable: bool) -> Self {
        let PlannedEntry {
            item: Item::Fragment(item),
            risks,
        } = entry
        else {
            unreachable!("template add appends file entries");
        };
        Self {
            template,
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
        return output.line(&porcelain::stored(&plan.template, "created", commit));
    }
    output.line(&format!(
        "Created template {} at commit {}.",
        escaped(&plan.template),
        escaped(commit)
    ))
}

/// Each added entry with its code marks, then the commit (`added` holds one entry at least).
pub fn print_added(added: &[Added], commit: &str, output: &Output) -> Result<(), CliError> {
    let mut lines = Vec::new();
    for entry in added {
        lines.extend(entry_lines(entry, commit, output));
    }
    lines.extend(
        added
            .first()
            .map(|entry| stored_line(entry.template, commit, output)),
    );
    lines.iter().try_for_each(|line| output.line(line))
}

fn entry_lines(added: &Added, commit: &str, output: &Output) -> Vec<String> {
    if output.is_porcelain() {
        let mut records = porcelain::added(added, commit);
        records.pop(); // its `stored` record: printed once, after every entry
        return records;
    }
    let mut lines = vec![added_summary(added)];
    lines.extend(code_mark(added.risks, output.stdout_style()));
    lines
}

fn stored_line(template: &str, commit: &str, output: &Output) -> String {
    if output.is_porcelain() {
        return porcelain::stored(template, "changed", commit);
    }
    format!(
        "Changed template {} at commit {}.",
        escaped(template),
        escaped(commit)
    )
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

#[cfg(test)]
mod tests;
