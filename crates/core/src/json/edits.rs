//! A plan of edits to the file's text: each replaces a byte range of the untouched text, and they
//! are made in one pass by offset, so everything no edit touches stays byte for byte (ADR-020 §4).
//! The combine of an apply and the 3-way update both build their result this way.

use std::ops::Range;

use super::layout::{line_indent, spreads_over_lines, Layout, NewEntry, Place};
use super::syntax::Node;

/// Text that takes the place of `span` in the file.
pub(super) struct Edit {
    pub span: Range<usize>,
    pub text: String,
}

pub(super) struct Edits<'a> {
    pub text: &'a str,
    pub layout: Layout<'a>,
    edits: Vec<Edit>,
}

impl<'a> Edits<'a> {
    /// `layout` writes the new text: the file's style, the values of the other side.
    pub fn new(text: &'a str, layout: Layout<'a>) -> Self {
        Self {
            text,
            layout,
            edits: Vec::new(),
        }
    }

    pub fn push(&mut self, edit: Edit) {
        self.edits.push(edit);
    }

    /// The value at `existing` written anew as the other side's `value`.
    pub fn replace(&mut self, existing: &Node, value: &Node) {
        let place = Place {
            indent: line_indent(self.text, existing.span.start),
            multiline: self.layout.pretty,
        };
        let text = self.layout.render(NewEntry::Element(value), place);
        self.push(Edit {
            span: existing.span.clone(),
            text,
        });
    }

    /// New entries go after the container's last one, laid out as its entries are.
    pub fn extend(&mut self, container: &Node, added: &[NewEntry]) {
        if added.is_empty() {
            return;
        }
        let entries = container.entry_spans();
        let edit = match entries.last() {
            None => self.filled(container, added),
            Some(last) if spreads_over_lines(self.text, container) => {
                let indent = line_indent(self.text, last.start);
                let lines = self.layout.entry_lines(added, indent);
                insertion(last.end, format!(",{}", lines.join(",")))
            }
            Some(last) => insertion(last.end, self.inline_entries(&entries, added)),
        };
        self.push(edit);
    }

    /// The container written anew with only `added` in it.
    pub fn filled(&self, container: &Node, added: &[NewEntry]) -> Edit {
        let span = container.span.clone();
        let brackets = (
            &self.text[span.start..=span.start],
            &self.text[span.end - 1..span.end],
        );
        let place = Place {
            indent: line_indent(self.text, span.start),
            multiline: self.layout.pretty,
        };
        let text = self.layout.enclose(brackets, added, place);
        Edit { span, text }
    }

    /// Entries on the container's line, separated as its first two are.
    fn inline_entries(&self, entries: &[Range<usize>], added: &[NewEntry]) -> String {
        let separator = match entries {
            [first, second, ..] => &self.text[first.end..second.start],
            _ => self.layout.inline_separator(),
        };
        let place = Place {
            indent: "",
            multiline: false,
        };
        let rendered = added.iter().map(|entry| self.layout.render(*entry, place));
        rendered.map(|text| format!("{separator}{text}")).collect()
    }

    /// The text with every edit made, in the order they occur, or `None` when two edits overlap
    /// (`handler-pitfalls.md`): one would write text the other took out.
    pub fn applied(mut self) -> Option<String> {
        self.edits
            .sort_by_key(|edit| (edit.span.start, edit.span.end));
        let mut written = String::with_capacity(self.text.len());
        let mut copied_up_to = 0;
        for edit in &self.edits {
            if edit.span.start < copied_up_to {
                return None;
            }
            written.push_str(&self.text[copied_up_to..edit.span.start]);
            written.push_str(&edit.text);
            copied_up_to = edit.span.end;
        }
        written.push_str(&self.text[copied_up_to..]);
        Some(written)
    }
}

pub(super) fn insertion(at: usize, text: String) -> Edit {
    Edit { span: at..at, text }
}
