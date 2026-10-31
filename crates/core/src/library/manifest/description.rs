//! Changing the description in the text of a `template.toml`, keeping every other byte (TSK-070).

use std::ops::Range;

use toml_edit::{ImDocument, Item as TomlItem};

use super::Manifest;
use crate::library::error::LibraryError;
use crate::library::paths::escaped_keeping_lines;

impl Manifest {
    /// The text of a `template.toml` whose description is `description` (REQ-003 §2.3), with
    /// every other byte as it was. Refused when the text is no valid template, or when its
    /// `[template]` has no description yet and is written inline or with dotted keys.
    pub fn replace_description(
        template: &str,
        text: &str,
        description: &str,
    ) -> Result<String, LibraryError> {
        let mut expected = Self::parse(template, text)?;
        expected.description = Some(description.to_string());
        let splice = description_splice(text).ok_or_else(|| unplaceable(template))?;
        let edited = splice.apply(text, &toml_string(description));
        match Self::parse(template, &edited) {
            Ok(manifest) if manifest == expected => Ok(edited),
            _ => Err(unplaceable(template)),
        }
    }
}

/// Where the description's TOML string goes: `range` of the old text gives way to the string with
/// `before` and `after` around it.
struct Splice {
    range: Range<usize>,
    before: String,
    after: String,
}

impl Splice {
    fn value(range: Range<usize>) -> Self {
        Self {
            range,
            before: String::new(),
            after: String::new(),
        }
    }

    fn line(at: usize, before: String, newline: &str) -> Self {
        Self {
            range: at..at,
            before: format!("{before}description = "),
            after: newline.to_string(),
        }
    }

    fn apply(&self, text: &str, literal: &str) -> String {
        let (head, tail) = (&text[..self.range.start], &text[self.range.end..]);
        [head, &self.before, literal, &self.after, tail].concat()
    }
}

/// Over the old value; else a line after the `[template]` header; else a new `[template]` table
/// at the end, where a table may always start. New line breaks follow the file's own.
fn description_splice(text: &str) -> Option<Splice> {
    let document = ImDocument::parse(text).ok()?;
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let Some(header) = document.get("template") else {
        let table = format!("{}[template]{newline}", separator(text, newline));
        return Some(Splice::line(text.len(), table, newline));
    };
    match header.get("description").and_then(TomlItem::span) {
        Some(range) => Some(Splice::value(range)),
        None => after_header(header, text, newline),
    }
}

/// The spot after the line of a `[template]` header; `None` for an inline or dotted table.
fn after_header(header: &TomlItem, text: &str, newline: &str) -> Option<Splice> {
    let TomlItem::Table(table) = header else {
        return None;
    };
    // The span starts at the header and runs over the whole table, so the header line ends at the
    // first line break after its start.
    let start = table.span().filter(|_| !table.is_dotted())?.start;
    Some(match text[start..].find('\n') {
        Some(offset) => Splice::line(start + offset + 1, String::new(), newline),
        None => Splice::line(text.len(), newline.to_string(), newline),
    })
}

/// What goes before a table appended to `text`: a blank line, unless the text is empty.
fn separator(text: &str, newline: &str) -> String {
    match text {
        "" => String::new(),
        _ if text.ends_with('\n') => newline.to_string(),
        _ => newline.repeat(2),
    }
}

fn unplaceable(template: &str) -> LibraryError {
    LibraryError::Unreadable {
        template: template.to_string(),
        message: "the description cannot be written in place; give `[template]` a header line"
            .to_string(),
    }
}

/// `text` as a TOML basic string that reads back exactly: multi-line when it has line breaks,
/// with control and invisible characters escaped, so the file shows no hidden text.
fn toml_string(text: &str) -> String {
    if text.contains('\n') {
        return format!("\"\"\"\n{}\"\"\"", multi_line_body(text));
    }
    format!(
        "\"{}\"",
        text.chars().map(escaped_character).collect::<String>()
    )
}

fn multi_line_body(text: &str) -> String {
    let mut body = String::with_capacity(text.len());
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '\n' => body.push('\n'),
            // A quote stays bare only when no quote follows: three in a row close the string.
            '"' if characters.peek().is_some_and(|next| *next != '"') => body.push('"'),
            other => body.push_str(&escaped_character(other)),
        }
    }
    body
}

fn escaped_character(character: char) -> String {
    match character {
        '\\' => "\\\\".to_string(),
        '"' => "\\\"".to_string(),
        '\t' => "\t".to_string(),
        '\r' => "\\r".to_string(),
        hidden if is_hidden(hidden) => unicode_escape(hidden),
        shown => shown.to_string(),
    }
}

/// Hidden as the core's escaping sees it (controls and invisible format characters).
fn is_hidden(character: char) -> bool {
    let text = character.to_string();
    escaped_keeping_lines(&text) != text
}

fn unicode_escape(character: char) -> String {
    match u32::from(character) {
        code @ 0..=0xFFFF => format!("\\u{code:04X}"),
        code => format!("\\U{code:08X}"),
    }
}
