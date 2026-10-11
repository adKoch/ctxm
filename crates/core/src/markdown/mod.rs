//! Markdown handler: the unit of merge is the heading section (ADR-006). `section-merge` adds a
//! fragment's sections into the matching headings, and an update merges section by section.

mod edits;
mod lines;
mod outline;
mod section_merge;
#[cfg(test)]
mod tests;
mod update;

use crate::handler::{Combination, Combined, FormatHandler, HandlerError};
use crate::merge::MergeOutcome;
use crate::strategy::Strategy;
use crate::text::TextHandler;

pub use section_merge::REPLACE_MARKER;

#[derive(Debug, Default)]
pub struct MarkdownHandler;

impl FormatHandler for MarkdownHandler {
    fn name(&self) -> &'static str {
        "markdown"
    }

    /// `section-merge` is the default for an existing Markdown target (ADR-003); the other
    /// strategies act on the whole text as plain text does.
    fn combine(&self, combination: &Combination) -> Result<Combined, HandlerError> {
        match combination.strategy {
            None | Some(Strategy::SectionMerge) => Ok(merge_sections(combination)),
            Some(_) => TextHandler::new().combine(combination),
        }
    }

    fn merge(&self, base: &str, ours: &str, theirs: &str) -> MergeOutcome {
        update::merge_by_section(base, ours, theirs)
    }
}

/// Text that is not UTF-8 has no headings to read; the fragment is appended unread.
fn merge_sections(combination: &Combination) -> Combined {
    let texts = (
        std::str::from_utf8(combination.existing),
        std::str::from_utf8(combination.fragment),
    );
    match texts {
        (Ok(existing), Ok(fragment)) => {
            Combined::changed(section_merge::section_merge(existing, fragment).into_bytes())
        }
        _ => append_unread(combination),
    }
}

fn append_unread(combination: &Combination) -> Combined {
    let appended = Combination {
        strategy: Some(Strategy::Append),
        ..*combination
    };
    TextHandler::new()
        .combine(&appended)
        .expect("text supports append")
}
