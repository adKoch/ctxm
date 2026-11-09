//! How the file is laid out, and new text written to match it (ADR-020 §4): the file's indentation
//! step, line ending and spacing after a colon, whatever the fragment uses.

use super::syntax::{Kind, Member, Node};
use crate::line_ending::LineEnding;

const DEFAULT_STEP: &str = "  ";
const DEFAULT_COLON: &str = ": ";

/// One side of the merge: its text and its parsed value.
pub(super) struct Document<'a> {
    pub text: &'a str,
    pub root: Node,
}

/// Something the fragment adds to a container: a member of an object or an entry of an array.
#[derive(Clone, Copy)]
pub(super) enum NewEntry<'a> {
    Member(&'a Member),
    Element(&'a Node),
}

/// Where new text goes: the indentation of its line, and whether it spreads over lines.
#[derive(Clone, Copy)]
pub(super) struct Place<'a> {
    pub indent: &'a str,
    pub multiline: bool,
}

pub(super) struct Layout<'a> {
    fragment: &'a str,
    pub line_ending: LineEnding,
    step: String,
    colon: String,
    /// Whether a container that is empty now spreads its new entries over lines.
    pub pretty: bool,
}

impl<'a> Layout<'a> {
    pub fn of(existing: &Document, fragment: &Document<'a>) -> Self {
        let step = indent_step(existing).or_else(|| indent_step(fragment));
        let colon = colon_spacing(existing).or_else(|| colon_spacing(fragment));
        Self {
            fragment: fragment.text,
            line_ending: LineEnding::of_file_or_fragment(
                existing.text.as_bytes(),
                fragment.text.as_bytes(),
            ),
            step: step.unwrap_or(DEFAULT_STEP).to_string(),
            colon: colon.unwrap_or(DEFAULT_COLON).to_string(),
            pretty: is_pretty(existing, fragment),
        }
    }

    /// `,` and the space the file puts after a colon, used between entries on one line.
    pub fn inline_separator(&self) -> &'static str {
        match self.colon.ends_with(' ') {
            true => ", ",
            false => ",",
        }
    }

    /// An entry from the fragment, written at `place`.
    pub fn render(&self, entry: NewEntry, place: Place) -> String {
        match entry {
            NewEntry::Member(member) => {
                let key = &self.fragment[member.key_span.clone()];
                let value = self.render_value(&member.value, place);
                format!("{key}{}{value}", self.colon)
            }
            NewEntry::Element(node) => self.render_value(node, place),
        }
    }

    /// A value the fragment wrote on one line keeps its text; a longer one takes the file's layout.
    fn render_value(&self, node: &Node, place: Place) -> String {
        let text = &self.fragment[node.span.clone()];
        let entries: Vec<NewEntry> = match &node.kind {
            _ if !text.contains('\n') => return text.to_string(),
            Kind::Object(members) => members.iter().map(NewEntry::Member).collect(),
            Kind::Array(nodes) => nodes.iter().map(NewEntry::Element).collect(),
            Kind::Scalar(_) => return text.to_string(),
        };
        let brackets = (&text[..1], &text[text.len() - 1..]);
        self.enclose(brackets, &entries, place)
    }

    /// Brackets around `entries`, each on its own line one step in when `place` is multiline.
    pub fn enclose(&self, brackets: (&str, &str), entries: &[NewEntry], place: Place) -> String {
        let (open, close) = brackets;
        if entries.is_empty() {
            return format!("{open}{close}");
        }
        if !place.multiline {
            let rendered: Vec<String> = entries.iter().map(|e| self.render(*e, place)).collect();
            return format!("{open}{}{close}", rendered.join(self.inline_separator()));
        }
        let inner = format!("{}{}", place.indent, self.step);
        let lines = self.entry_lines(entries, &inner);
        let eol = self.line_ending.as_str();
        format!("{open}{}{eol}{}{close}", lines.join(","), place.indent)
    }

    /// Each entry on a new line at `indent`, without the commas between them.
    pub fn entry_lines(&self, entries: &[NewEntry], indent: &str) -> Vec<String> {
        let place = Place {
            indent,
            multiline: true,
        };
        let eol = self.line_ending.as_str();
        let lines = entries.iter().map(|entry| self.render(*entry, place));
        lines.map(|line| format!("{eol}{indent}{line}")).collect()
    }
}

/// The spaces or tabs that start the line `offset` is on.
pub(super) fn line_indent(text: &str, offset: usize) -> &str {
    let line_start = text[..offset].rfind('\n').map_or(0, |at| at + 1);
    let line = &text[line_start..];
    let width = line.len() - line.trim_start_matches([' ', '\t']).len();
    &line[..width.min(offset - line_start)]
}

/// Whether the entries of `container` start on a line of their own.
pub(super) fn spreads_over_lines(text: &str, container: &Node) -> bool {
    let entries = container.entry_spans();
    entries
        .first()
        .is_some_and(|first| text[container.span.start..first.start].contains('\n'))
}

/// The first container whose entries sit on their own lines shows one step of indentation.
fn indent_step<'t>(document: &Document<'t>) -> Option<&'t str> {
    containers(&document.root).into_iter().find_map(|node| {
        let text = document.text;
        let first = node.entry_spans().first()?.start;
        let outer = line_indent(text, node.span.start);
        let inner = line_indent(text, first);
        let step = inner.strip_prefix(outer)?;
        (spreads_over_lines(text, node) && !step.is_empty()).then_some(step)
    })
}

/// What the document writes between a key and its value, when that stays on one line.
fn colon_spacing<'t>(document: &Document<'t>) -> Option<&'t str> {
    containers(&document.root).into_iter().find_map(|node| {
        let Kind::Object(members) = &node.kind else {
            return None;
        };
        let member = members.first()?;
        let between = &document.text[member.key_span.end..member.value.span.start];
        (!between.contains('\n')).then_some(between)
    })
}

/// A file on one line stays on one line; an empty one follows the fragment.
fn is_pretty(existing: &Document, fragment: &Document) -> bool {
    let spread = |document: &Document| document.text[document.root.span.clone()].contains('\n');
    spread(existing) || (existing.root.entry_spans().is_empty() && spread(fragment))
}

/// Every object and array, in the order they open in the text.
fn containers(root: &Node) -> Vec<&Node> {
    let mut found = Vec::new();
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        match &node.kind {
            Kind::Object(members) => pending.extend(members.iter().rev().map(|m| &m.value)),
            Kind::Array(entries) => pending.extend(entries.iter().rev()),
            Kind::Scalar(_) => continue,
        }
        found.push(node);
    }
    found
}
