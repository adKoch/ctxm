//! Markdown handler unit tests by topic; the helpers below are shared by the topic files.

mod byte_order_mark;
mod edges;
mod front_matter;
mod headings;
mod invalid_content;
mod line_endings;
mod merge;
mod merge_types;
mod replace;
mod restore;
mod update;

use super::outline::Outline;
use super::*;

fn combine_with(merge_type: Option<MergeType>, existing: &[u8], fragment: &[u8]) -> String {
    let combination = Combination {
        target: "CLAUDE.md",
        existing,
        fragment,
        merge_type,
    };
    let combined = MarkdownHandler.combine(&combination).expect("combines");
    String::from_utf8(combined.content).expect("text result")
}

fn markdown_merge(existing: &str, fragment: &str) -> String {
    combine_with(
        Some(MergeType::MarkdownMerge),
        existing.as_bytes(),
        fragment.as_bytes(),
    )
}

fn markdown_replace(existing: &str, fragment: &str) -> String {
    combine_with(
        Some(MergeType::MarkdownReplace),
        existing.as_bytes(),
        fragment.as_bytes(),
    )
}

fn titles(text: &str) -> Vec<String> {
    let outline = Outline::parse(text);
    let sections = outline.sections().iter();
    sections.map(|section| section.title.clone()).collect()
}
