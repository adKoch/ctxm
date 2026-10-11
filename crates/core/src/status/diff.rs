//! A file's local edits as a unified diff, from what ctxm wrote (`a/`) to what is on disk (`b/`).
//! File content is untrusted text: every control and invisible character in it is escaped with
//! the workspace's one grammar, and only `\n` splits lines, so an edit cannot hide characters or
//! forge lines on the user's terminal (ADR-014 §4).

use diffy::{DiffOptions, Line};

use super::{Comparison, Current};
use crate::library::{escaped, escaped_keeping_lines};

/// The diff's lines, without line breaks. Empty when the file is as ctxm wrote it or cannot be
/// read (its state says why). A missing file is a diff to `/dev/null`; content that is not
/// UTF-8 gives one `Binary files ... differ` line.
pub fn local_diff(comparison: &Comparison) -> Vec<String> {
    let current = match &comparison.current {
        Current::Bytes(bytes) if *bytes == comparison.rendered => return Vec::new(),
        Current::Bytes(bytes) => Some(bytes.as_slice()),
        Current::Missing => None,
        Current::Unreadable(_) => return Vec::new(),
    };
    let path = escaped(&comparison.path);
    let old_name = format!("a/{path}");
    let new_name = current.map_or_else(|| "/dev/null".to_string(), |_| format!("b/{path}"));
    let old_text = std::str::from_utf8(&comparison.rendered);
    let new_text = std::str::from_utf8(current.unwrap_or_default());
    let (Ok(old_text), Ok(new_text)) = (old_text, new_text) else {
        return vec![format!("Binary files {old_name} and {new_name} differ")];
    };
    let mut lines = vec![format!("--- {old_name}"), format!("+++ {new_name}")];
    lines.extend(hunk_lines(old_text, new_text));
    lines
}

fn hunk_lines(old_text: &str, new_text: &str) -> Vec<String> {
    let patch = DiffOptions::new().create_patch(old_text, new_text);
    let mut lines = Vec::new();
    for hunk in patch.hunks() {
        lines.push(format!("@@ -{} +{} @@", hunk.old_range(), hunk.new_range()));
        for line in hunk.lines() {
            let (prefix, text) = match line {
                Line::Context(text) => (' ', *text),
                Line::Delete(text) => ('-', *text),
                Line::Insert(text) => ('+', *text),
            };
            push_line(&mut lines, prefix, text);
        }
    }
    lines
}

/// A line of the hunk; its text ends in `\n` unless it is the last line of a file without one.
fn push_line(lines: &mut Vec<String>, prefix: char, text: &str) {
    let (body, ended) = match text.strip_suffix('\n') {
        Some(body) => (body, true),
        None => (text, false),
    };
    lines.push(format!("{prefix}{}", escaped_keeping_lines(body)));
    if !ended {
        lines.push("\\ No newline at end of file".to_string());
    }
}

#[cfg(test)]
mod tests;
