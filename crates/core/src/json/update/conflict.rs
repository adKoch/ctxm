//! A key changed differently on both sides: its lines in the file give way to diff3-style markers
//! around the three versions of the member (`line-merge/conflict-markers.md`), the markers the
//! line-based merge writes, each on its own line in the file's line ending.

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

/// The three versions of a conflicting member; `None` where the key is absent.
pub(super) struct ConflictingMember<'a> {
    pub base: Option<&'a Member>,
    pub ours: &'a Member,
    pub theirs: Option<&'a Member>,
}

/// The lines of the file's member, and how a version is written in their place.
struct MemberLines {
    span: Range<usize>,
    indent: String,
    comma: &'static str,
}

impl Sides<'_> {
    /// `None` when the member shares a line with another entry: no whole lines show it.
    pub fn marked(&self, ours_text: &str, member: &ConflictingMember) -> Option<Edit> {
        let lines = member_lines(ours_text, member.ours)?;
        let eol = self.line_ending.as_str();
        let text = format!(
            "<<<<<<< ours{eol}{}||||||| original{eol}{}======={eol}{}>>>>>>> theirs{eol}",
            &ours_text[lines.span.clone()],
            self.version(&lines, self.base, member.base),
            self.version(&lines, self.theirs, member.theirs),
        );
        Some(Edit {
            span: lines.span,
            text,
        })
    }

    /// The member as that side writes it, at the file's indentation and with the file's comma.
    fn version(&self, lines: &MemberLines, text: &str, member: Option<&Member>) -> String {
        member.map_or_else(String::new, |member| {
            let written = &text[member.key_span.start..member.value.span.end];
            let written = self.line_ending.apply_to_str(written);
            let eol = self.line_ending.as_str();
            format!("{}{written}{}{eol}", lines.indent, lines.comma)
        })
    }
}

/// From the start of the key's line to the end of the value's line, its break included; only
/// spaces, tabs and a comma may share those lines with the member.
fn member_lines(text: &str, member: &Member) -> Option<MemberLines> {
    let start = member.key_span.start;
    if !starts_line(text, start) {
        return None;
    }
    let after = &text[member.value.span.end..];
    let rest = after.trim_start_matches([' ', '\t']);
    let (comma, rest) = match rest.strip_prefix(',') {
        Some(rest) => (",", rest.trim_start_matches([' ', '\t'])),
        None => ("", rest),
    };
    let rest_after_break = rest
        .strip_prefix("\r\n")
        .or_else(|| rest.strip_prefix('\n'))?;
    let end = text.len() - rest_after_break.len();
    let indent = text[line_start(text, start)..start].to_string();
    Some(MemberLines {
        span: line_start(text, start)..end,
        indent,
        comma,
    })
}
