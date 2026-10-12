//! Markdown handler: the unit of merge is the heading section (ADR-006). `markdown-merge` adds a
//! fragment's sections into the matching headings, `markdown-replace` replaces them (ADR-011),
//! and an update merges section by section.

mod edits;
mod lines;
mod outline;
mod restore;
mod section_merge;
#[cfg(test)]
mod tests;
mod update;

use crate::byte_order_mark;
use crate::handler::{
    Combination, Combined, ContentProblem, ContentSource, FormatHandler, HandlerError, WarningKind,
};
use crate::merge::MergeOutcome;
use crate::merge_type::MergeType;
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
        byte_order_mark::merge_unmarked(base, ours, theirs, update::merge_by_section)
    }
}

impl MarkdownHandler {
    /// The 3-way merge of an unapply (ADR-016): `rendered` the stored render, `current` the file on
    /// disk, `original` the stored base. The template's sections and lines come out section by
    /// section; a user edit conflicts only where it overlaps them, not where it touches them.
    pub fn restore(&self, rendered: &str, current: &str, original: &str) -> MergeOutcome {
        restore::restore(rendered, current, original)
    }
}

fn combine_sections(combination: &Combination, mode: Mode) -> Combined {
    match read_texts(combination) {
        Ok((existing, fragment)) => {
            Combined::changed(section_merge::combine(existing, fragment, mode).into_bytes())
        }
        Err(source) => Combined::unreadable(combination, source, ContentProblem::NotUtf8Text),
    }
}

/// Text that is not UTF-8 has no headings to read; a section merge is never swapped for an append.
fn read_texts<'a>(combination: &Combination<'a>) -> Result<(&'a str, &'a str), ContentSource> {
    let existing =
        std::str::from_utf8(combination.existing).map_err(|_| ContentSource::Existing)?;
    let fragment =
        std::str::from_utf8(combination.fragment).map_err(|_| ContentSource::Fragment)?;
    // Kept, the fragment's mark would land mid-file and hide the heading after it (ADR-014).
    let (_, fragment) = byte_order_mark::split_str(fragment);
    Ok((existing, fragment))
}
