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

/// A file empty in substance (a BOM and line breaks only) as its BOM and the text to plan
/// against, which is empty: the fragment then goes in with no blank line around it. Any other
/// text has no BOM part and is planned as it is.
pub(super) fn split_empty_file(text: &str) -> (&str, &str) {
    let bom_len = if text.starts_with('\u{feff}') {
        '\u{feff}'.len_utf8()
    } else {
        0
    };
    let (bom, rest) = text.split_at(bom_len);
    if rest
        .chars()
        .all(|character| matches!(character, '\r' | '\n'))
    {
        (bom, "")
    } else {
        ("", text)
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
