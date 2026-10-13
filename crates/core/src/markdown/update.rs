//! The 3-way merge of an update (ADR-004, ADR-006): per section first, then line-based.
//!
//! When base, ours and theirs have the same headings in the same places, each section merges on
//! its own, so edits in neighbouring sections never touch. When a side added, removed, renamed
//! or moved a heading, the sections no longer line up and the whole text merges line by line.

use crate::merge::{line_ending_of, merge_lines, merge_lines_in, MergeOutcome};

use super::outline::Outline;

pub(super) fn merge_by_section(base: &str, ours: &str, theirs: &str) -> MergeOutcome {
    let (base_chunks, our_chunks, their_chunks) = (chunks(base), chunks(ours), chunks(theirs));
    if !same_headings(&base_chunks, &our_chunks) || !same_headings(&base_chunks, &their_chunks) {
        return merge_lines(base, ours, theirs);
    }
    // A section may hold no line break: its markers take the whole file's line ending.
    let style = line_ending_of(ours);
    let merged = base_chunks
        .iter()
        .zip(&our_chunks)
        .zip(&their_chunks)
        .map(|((base, ours), theirs)| merge_lines_in([base.text, ours.text, theirs.text], style));
    join(merged)
}

/// A section's own text (heading to the next heading), named by its path of headings.
pub(super) struct Chunk<'a> {
    pub path: String,
    pub text: &'a str,
}

pub(super) fn chunks(text: &str) -> Vec<Chunk<'_>> {
    let outline = Outline::parse(text);
    let mut starts = vec![0];
    starts.extend(outline.sections().iter().map(|section| section.start));
    starts.push(text.len());
    let mut ancestors: Vec<(usize, &str)> = Vec::new();
    let mut chunks = vec![Chunk {
        path: String::new(),
        text: outline.preamble(),
    }];
    for (section, bounds) in outline.sections().iter().zip(starts.windows(2).skip(1)) {
        ancestors.retain(|(level, _)| *level < section.level);
        ancestors.push((section.level, &section.title));
        chunks.push(Chunk {
            path: path_of(&ancestors),
            text: &text[bounds[0]..section.own_end],
        });
    }
    chunks
}

fn path_of(ancestors: &[(usize, &str)]) -> String {
    let named = ancestors
        .iter()
        .map(|(level, title)| format!("{level}:{title}"));
    named.collect::<Vec<_>>().join("/")
}

fn same_headings(left: &[Chunk], right: &[Chunk]) -> bool {
    left.len() == right.len() && left.iter().zip(right).all(|(a, b)| a.path == b.path)
}

/// Clean when every section merged cleanly; otherwise the text with each conflict marked.
fn join(merged: impl Iterator<Item = MergeOutcome>) -> MergeOutcome {
    let mut text = String::new();
    let mut conflicted = false;
    for outcome in merged {
        match outcome {
            MergeOutcome::Clean(part) => text.push_str(&part),
            MergeOutcome::Conflicted(part) => {
                conflicted = true;
                text.push_str(&part);
            }
        }
    }
    if conflicted {
        MergeOutcome::Conflicted(text)
    } else {
        MergeOutcome::Clean(text)
    }
}
