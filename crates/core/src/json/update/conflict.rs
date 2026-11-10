//! A key changed differently on both sides: its lines in the file give way to diff3-style markers
//! around the three versions of the member (`line-merge/conflict-markers.md`), the markers the
//! line-based merge writes, each on its own line in the file's line ending. Keeping any one
//! section and deleting the markers leaves valid JSON.

use std::ops::Range;

use super::removal::{line_start, starts_line};
use crate::json::edits::Edit;
use crate::json::syntax::Member;
use crate::line_ending::LineEnding;

/// The texts of the base and the new render, which the other two versions come from, and the
/// file's line ending.
pub(super) struct Sides<'a> {
    pub base: &'a str,
    pub theirs: &'a str,
    pub line_ending: LineEnding,
}

/// The three versions of a conflicting member (`None` where the key is absent), and the file's
/// member before it.
pub(super) struct ConflictingMember<'a> {
    pub base: Option<&'a Member>,
    pub ours: &'a Member,
    pub theirs: Option<&'a Member>,
    pub previous: Option<&'a Member>,
}

/// The lines of a member of the file, and how a version is written in their place.
struct MemberLines {
    span: Range<usize>,
    value_end: usize,
    indent: String,
    comma: &'static str,
}

/// The lines of the member before a last one, which each section starts with: a section without
/// the key keeps them without their comma, so no comma is left before the object's `}`.
struct Lead {
    start: usize,
    kept: String,
    without_comma: String,
}

impl Sides<'_> {
    /// `None` when the member, or the one before it that the block takes in, shares a line with
    /// another entry: no whole lines show it.
    pub fn marked(&self, ours_text: &str, member: &ConflictingMember) -> Option<Edit> {
        let lines = member_lines(ours_text, member.ours)?;
        let lead = lead(ours_text, member, &lines)?;
        let span = lead.start..lines.span.end;
        let eol = self.line_ending.as_str();
        let text = format!(
            "<<<<<<< ours{eol}{}||||||| original{eol}{}======={eol}{}>>>>>>> theirs{eol}",
            &ours_text[span.clone()],
            self.section(&lead, &lines, (self.base, member.base)),
            self.section(&lead, &lines, (self.theirs, member.theirs)),
        );
        Some(Edit { span, text })
    }

    /// One side's section: the lead, then the member as that side writes it at the file's
    /// indentation and with the file's comma; the lead without its comma when the key is absent.
    fn section(&self, lead: &Lead, lines: &MemberLines, side: (&str, Option<&Member>)) -> String {
        let (text, member) = side;
        member.map_or_else(
            || lead.without_comma.clone(),
            |member| {
                let written = &text[member.key_span.start..member.value.span.end];
                let written = self.line_ending.apply_to_str(written);
                let eol = self.line_ending.as_str();
                format!("{}{}{written}{}{eol}", lead.kept, lines.indent, lines.comma)
            },
        )
    }
}

/// The block takes in the member before only when the conflicting one is last (no comma of its
/// own) and a section has no key; otherwise the lead is empty. `None` when the member before has
/// its comma on a later line, the conflicting member's: no block keeps that comma right.
fn lead(text: &str, member: &ConflictingMember, lines: &MemberLines) -> Option<Lead> {
    let empty_section = member.base.is_none() || member.theirs.is_none();
    match member.previous {
        Some(previous) if comma_on_a_later_line(text, previous) => None,
        Some(previous) if lines.comma.is_empty() && empty_section => {
            Some(Lead::of(text, &member_lines(text, previous)?))
        }
        _ => Some(Lead {
            start: lines.span.start,
            kept: String::new(),
            without_comma: String::new(),
        }),
    }
}

impl Lead {
    fn of(text: &str, previous: &MemberLines) -> Self {
        let kept = &text[previous.span.clone()];
        let (value, after) = kept.split_at(previous.value_end - previous.span.start);
        Self {
            start: previous.span.start,
            kept: kept.to_string(),
            without_comma: format!("{value}{}", after.replacen(',', "", 1)),
        }
    }
}

/// From the start of the key's line to the end of the value's line, its break included; only
/// spaces, tabs and a comma may share those lines with the member. `None` as well when the
/// member's comma is on a later line: a section without it would leave that comma stray.
fn member_lines(text: &str, member: &Member) -> Option<MemberLines> {
    let start = member.key_span.start;
    if !starts_line(text, start) || comma_on_a_later_line(text, member) {
        return None;
    }
    let value_end = member.value.span.end;
    let (comma, after_lines) = comma_and_line_break(&text[value_end..])?;
    Some(MemberLines {
        span: line_start(text, start)..text.len() - after_lines.len(),
        value_end,
        indent: text[line_start(text, start)..start].to_string(),
        comma,
    })
}

/// The comma on the rest of the value's line, if any, and the text after that line's break;
/// `None` when anything else shares the line.
fn comma_and_line_break(after_value: &str) -> Option<(&'static str, &str)> {
    let rest = after_value.trim_start_matches([' ', '\t']);
    let (comma, rest) = match rest.strip_prefix(',') {
        Some(rest) => (",", rest.trim_start_matches([' ', '\t'])),
        None => ("", rest),
    };
    let after_break = rest
        .strip_prefix("\r\n")
        .or_else(|| rest.strip_prefix('\n'))?;
    Some((comma, after_break))
}

/// A comma at the start of the next line, or on a line of its own, rather than after the value.
fn comma_on_a_later_line(text: &str, member: &Member) -> bool {
    let after_value = &text[member.value.span.end..];
    let on_its_line = after_value.trim_start_matches([' ', '\t']).starts_with(',');
    let next = after_value.trim_start_matches([' ', '\t', '\r', '\n']);
    !on_its_line && next.starts_with(',')
}
