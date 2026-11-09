//! Combining a fragment into an existing JSON file (ADR-020 §2–4): objects by key all the way
//! down, arrays by union. The result is a list of edits to the file's text, so everything the
//! fragment does not touch stays byte for byte.

use std::ops::Range;

use super::layout::{line_indent, spreads_over_lines, Document, Layout, NewEntry, Place};
use super::syntax::{Kind, Member, Node};

/// What happens when both sides have a key with different values that are not both objects or
/// both arrays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Clash {
    KeepExisting,
    UseFragment,
}

/// The existing text with the fragment merged in.
pub(super) fn merge(existing: &Document, fragment: &Document, clash: Clash) -> String {
    let mut plan = Plan {
        text: existing.text,
        layout: Layout::of(existing, fragment),
        clash,
        edits: Vec::new(),
    };
    plan.merge_value(&existing.root, &fragment.root);
    plan.applied()
}

/// Text that takes the place of `span` in the existing file.
struct Edit {
    span: Range<usize>,
    text: String,
}

struct Plan<'a> {
    text: &'a str,
    layout: Layout<'a>,
    clash: Clash,
    edits: Vec<Edit>,
}

impl Plan<'_> {
    fn merge_value(&mut self, existing: &Node, fragment: &Node) {
        match (&existing.kind, &fragment.kind) {
            (Kind::Object(members), Kind::Object(from)) => {
                self.merge_members(existing, members, from)
            }
            (Kind::Array(entries), Kind::Array(from)) => self.add_missing(existing, entries, from),
            _ if self.clash == Clash::UseFragment && !existing.same_value(fragment) => {
                self.replace(existing, fragment)
            }
            _ => {}
        }
    }

    fn merge_members(&mut self, object: &Node, members: &[Member], from: &[Member]) {
        let mut added = Vec::new();
        for member in from {
            match Member::find(members, &member.key) {
                Some(found) => self.merge_value(&found.value, &member.value),
                None => added.push(NewEntry::Member(member)),
            }
        }
        self.extend(object, &added);
    }

    /// The fragment's entries the array lacks, in the fragment's order, each once.
    fn add_missing(&mut self, array: &Node, entries: &[Node], from: &[Node]) {
        let mut added: Vec<&Node> = Vec::new();
        for node in from {
            let mut present = entries.iter().chain(added.iter().copied());
            if !present.any(|entry| entry.same_value(node)) {
                added.push(node);
            }
        }
        let added: Vec<NewEntry> = added.into_iter().map(NewEntry::Element).collect();
        self.extend(array, &added);
    }

    fn replace(&mut self, existing: &Node, fragment: &Node) {
        let place = Place {
            indent: line_indent(self.text, existing.span.start),
            multiline: self.layout.pretty,
        };
        let text = self.layout.render(NewEntry::Element(fragment), place);
        self.edits.push(Edit {
            span: existing.span.clone(),
            text,
        });
    }

    /// New entries go after the container's last one, laid out as its entries are.
    fn extend(&mut self, container: &Node, added: &[NewEntry]) {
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
        self.edits.push(edit);
    }

    /// An empty container written anew with the added entries.
    fn filled(&self, container: &Node, added: &[NewEntry]) -> Edit {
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

    /// The text with every edit made, in the order they occur.
    fn applied(mut self) -> String {
        self.edits.sort_by_key(|edit| edit.span.start);
        let mut written = String::with_capacity(self.text.len());
        let mut copied_up_to = 0;
        for edit in &self.edits {
            written.push_str(&self.text[copied_up_to..edit.span.start]);
            written.push_str(&edit.text);
            copied_up_to = edit.span.end;
        }
        written.push_str(&self.text[copied_up_to..]);
        written
    }
}

fn insertion(at: usize, text: String) -> Edit {
    Edit { span: at..at, text }
}
