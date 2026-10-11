//! Markdown handler: the unit of merge is the heading section (ADR-006). `markdown-merge` adds a
//! fragment's sections into the matching headings, `markdown-replace` replaces them (ADR-011),
//! and an update merges section by section.

mod edits;
mod lines;
mod outline;
mod section_merge;
#[cfg(test)]
mod tests;
mod update;

use crate::handler::{Combination, Combined, FormatHandler, HandlerError, WarningKind};
use crate::merge::MergeOutcome;
use crate::merge_type::MergeType;
use crate::text::TextHandler;
use section_merge::Mode;

#[derive(Debug, Default)]
pub struct MarkdownHandler;

impl FormatHandler for MarkdownHandler {
    fn name(&self) -> &'static str {
        "markdown"
    }

    /// `markdown-merge` is the default for an existing Markdown target (ADR-003, ADR-011).
    fn combine(&self, combination: &Combination) -> Result<Combined, HandlerError> {
        match combination.merge_type {
            None | Some(MergeType::MarkdownMerge) => Ok(combine_sections(combination, Mode::Merge)),
            Some(MergeType::MarkdownReplace) => Ok(combine_sections(combination, Mode::Replace)),
            Some(MergeType::Replace) => Ok(Combined::changed(combination.fragment.to_vec())),
            Some(MergeType::SkipIfExists) => Ok(Combined::unchanged(
                combination,
                WarningKind::SkippedExisting,
            )),
            Some(other) => Err(HandlerError::unsupported(self.name(), combination, other)),
        }
    }

    fn merge(&self, base: &str, ours: &str, theirs: &str) -> MergeOutcome {
        update::merge_by_section(base, ours, theirs)
    }
}

/// Text that is not UTF-8 has no headings to read; the fragment is appended unread.
fn combine_sections(combination: &Combination, mode: Mode) -> Combined {
    let texts = (
        std::str::from_utf8(combination.existing),
        std::str::from_utf8(combination.fragment),
    );
    match texts {
        (Ok(existing), Ok(fragment)) => {
            Combined::changed(section_merge::combine(existing, fragment, mode).into_bytes())
        }
        _ => append_unread(combination),
    }
}

fn append_unread(combination: &Combination) -> Combined {
    let appended = Combination {
        merge_type: Some(MergeType::Append),
        ..*combination
    };
    TextHandler::new()
        .combine(&appended)
        .expect("text supports append")
}
