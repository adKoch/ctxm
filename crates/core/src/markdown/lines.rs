//! Line helpers for Markdown text: blank-line trimming and list-item detection.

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

/// The text after a leading YAML front matter block; the text itself when there is none.
pub(super) fn strip_front_matter(text: &str) -> &str {
    let mut lines = text.split_inclusive('\n');
    if lines.next().map(str::trim_end) != Some("---") {
        return text;
    }
    let mut offset = text.find('\n').map_or(text.len(), |newline| newline + 1);
    for line in lines {
        offset += line.len();
        if matches!(line.trim_end(), "---" | "...") {
            return &text[offset..];
        }
    }
    text
}

fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}
