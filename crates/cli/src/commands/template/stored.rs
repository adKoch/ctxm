//! What `template new` and `template add` print once the commit is made: for people a sentence,
//! for scripts the `added`, `mark` and `stored` records (`crate::porcelain`, `docs/cli.md`). The
//! added entry's code marks are the core's, worded as an apply's review words them (ADR-008 §2).

use ctxm_core::library::{escaped, AuthorPlan, Item, PlannedEntry};

use crate::commands::apply::review::code_mark;
use crate::error::CliError;
use crate::output::Output;
use crate::porcelain;
pub use crate::porcelain::Added;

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
        return output.line(&porcelain::stored(&plan.template, "created", commit));
    }
    output.line(&format!(
        "Created template {} at commit {}.",
        escaped(&plan.template),
        escaped(commit)
    ))
}

pub fn print_added(added: &Added, commit: &str, output: &Output) -> Result<(), CliError> {
    let lines = if output.is_porcelain() {
        porcelain::added(added, commit)
    } else {
        added_lines(added, commit, output)
    };
    lines.iter().try_for_each(|line| output.line(line))
}

fn added_lines(added: &Added, commit: &str, output: &Output) -> Vec<String> {
    let mut lines = vec![added_summary(added)];
    lines.extend(code_mark(added.risks, output.stdout_style()));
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

#[cfg(test)]
mod tests;
