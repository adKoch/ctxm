//! Line helpers for Markdown text: blank-line trimming, list-item detection, front matter.

use pulldown_cmark::{Event, Options, Parser, Tag};

/// Offset just after the last non-blank line of `text[from..to]`; `from` when all are blank.
pub(super) fn content_end(text: &str, from: usize, to: usize) -> usize {
    let mut offset = from;
    let mut end = from;
    for line in text[from..to].split_inclusive('\n') {
        offset += line.len();
        if !is_blank(line) {
            end = offset;
        }
    }
    end
}

/// The block without blank lines before and after it; inner blank lines stay.
pub(super) fn trim_blank_lines(block: &str) -> &str {
    let start = block
        .split_inclusive('\n')
        .take_while(|line| is_blank(line))
        .map(str::len)
        .sum();
    let end = content_end(block, start, block.len());
    &block[start..end]
}

pub(super) fn last_line(text: &str) -> &str {
    let trimmed = text.trim_end_matches(['\n', '\r']);
    trimmed.rsplit('\n').next().unwrap_or("")
}

pub(super) fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or("")
}

/// A bullet (`-`, `*`, `+`) or numbered (`1.`, `1)`) list item line.
pub(super) fn is_list_item(line: &str) -> bool {
    let line = line.trim_start();
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    let rest = &line[digits..];
    let marker = if digits > 0 {
        rest.strip_prefix(['.', ')'])
    } else {
        rest.strip_prefix(['-', '*', '+'])
    };
    marker.is_some_and(|after| after.starts_with([' ', '\t']))
}

/// The file as the merge plans against it. A file empty in substance (a BOM and line breaks only)
/// is planned as empty, so the fragment goes in with no blank line around it; any other file is
/// planned as it is.
pub(super) struct PlannedFile<'a> {
    pub original: &'a str,
    pub text: &'a str,
    bom: &'a str,
}

impl<'a> PlannedFile<'a> {
    pub fn of(original: &'a str) -> Self {
        let bom_len = if original.starts_with('\u{feff}') {
            '\u{feff}'.len_utf8()
        } else {
            0
        };
        let (bom, rest) = original.split_at(bom_len);
        let only_breaks = rest
            .chars()
            .all(|character| matches!(character, '\r' | '\n'));
        let (bom, text) = if only_breaks {
            (bom, "")
        } else {
            ("", original)
        };
        Self {
            original,
            text,
            bom,
        }
    }

    /// The merged file; a plan that changed nothing leaves the file byte-identical (ADR-006).
    pub fn with_edits_applied(&self, applied: String) -> String {
        if applied == self.text {
            return self.original.to_string();
        }
        format!("{}{}", self.bom, applied)
    }
}

/// The text after a leading YAML front matter block; the text itself when there is none. The
/// parser decides what a block is, the same way as when the outline reads the headings.
pub(super) fn strip_front_matter(text: &str) -> &str {
    let body = text.strip_prefix('\u{feff}').unwrap_or(text);
    let options = Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    match Parser::new_ext(body, options).into_offset_iter().next() {
        Some((Event::Start(Tag::MetadataBlock(_)), block)) => {
            &body[next_line_start(body, block.end)..]
        }
        _ => text,
    }
}

/// Offset of the start of the line after the one `offset` is on; `offset` itself when it already
/// starts a line, and the text length when that line is the last.
pub(super) fn next_line_start(text: &str, offset: usize) -> usize {
    if offset >= text.len() || text[..offset].ends_with('\n') {
        return offset;
    }
    text[offset..]
        .find('\n')
        .map_or(text.len(), |newline| offset + newline + 1)
}

fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}
