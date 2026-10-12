//! The sections of one side of a restore, and where they sit against the base's: sections line
//! up by their path of headings, and by which of the sections of one path they are.

use std::collections::HashMap;

use super::super::lines::content_end;
use super::super::update::{chunks, Chunk};
use crate::line_ending::LineEnding;

/// One section's own text, split into its lines up to the last one that is not blank, and the
/// blank lines after them.
pub(super) struct Part<'a> {
    path: String,
    /// Which section of that path, counted from the top.
    occurrence: usize,
    pub text: &'a str,
    /// A last line without a line break gets one, so it compares equal with the same line
    /// followed by more text; `added_break` says which, to take it off again.
    pub body: String,
    pub added_break: Option<&'static str>,
    pub tail: &'a str,
}

/// The parts of `text`; `other` gives the line ending when `text` has no line break.
pub(super) fn parts<'a>(text: &'a str, other: &str) -> Vec<Part<'a>> {
    let ending = LineEnding::of_file_or_fragment(text.as_bytes(), other.as_bytes());
    let mut seen: HashMap<String, usize> = HashMap::new();
    let parts = chunks(text).into_iter().map(|chunk| {
        let count = seen.entry(chunk.path.clone()).or_default();
        *count += 1;
        part(chunk, *count - 1, ending)
    });
    parts.collect()
}

fn part(chunk: Chunk<'_>, occurrence: usize, ending: LineEnding) -> Part<'_> {
    let Chunk { path, text } = chunk;
    let (body, tail) = text.split_at(content_end(text, 0, text.len()));
    let added_break =
        (!body.is_empty() && !body.ends_with('\n')).then(|| ending.break_after(body.as_bytes()));
    Part {
        path,
        occurrence,
        text,
        body: format!("{body}{}", added_break.unwrap_or("")),
        added_break,
        tail,
    }
}

impl Part<'_> {
    fn place(&self) -> (&str, usize) {
        (&self.path, self.occurrence)
    }
}

/// Where each place of the base is.
fn places_of<'b>(base: &'b [Part]) -> HashMap<(&'b str, usize), usize> {
    let places = base.iter().enumerate();
    places.map(|(at, part)| (part.place(), at)).collect()
}

/// A side's parts, placed against the base's.
pub(super) struct Side<'a> {
    parts: Vec<Part<'a>>,
    /// Per base part, the side's part of the same place.
    at: Vec<Option<usize>>,
    /// Per base part, the side's parts the base does not have that follow it.
    after: Vec<Vec<usize>>,
}

impl<'a> Side<'a> {
    /// `None` when the side has the base's sections in another order.
    pub fn of(parts: Vec<Part<'a>>, base: &[Part]) -> Option<Self> {
        let places = places_of(base);
        let mut side = Self {
            at: vec![None; base.len()],
            after: vec![Vec::new(); base.len()],
            parts: Vec::new(),
        };
        let mut last: Option<usize> = None;
        for (at, part) in parts.iter().enumerate() {
            match places.get(&part.place()) {
                Some(&found) if last.is_none_or(|last| found > last) => {
                    side.at[found] = Some(at);
                    last = Some(found);
                }
                Some(_) => return None,
                None => side.after[last?].push(at),
            }
        }
        side.parts = parts;
        Some(side)
    }

    /// The side's part at the place of the base's part `at`.
    pub fn at(&self, at: usize) -> Option<&Part<'a>> {
        self.at[at].map(|found| &self.parts[found])
    }

    /// The side's own parts after the base's part `at`.
    pub fn added_after(&self, at: usize) -> Added<'a> {
        let found = &self.after[at];
        // The first part is the preamble, which every side has, so an added part has one before.
        let spacing = found
            .first()
            .map_or("", |&index| self.parts[index - 1].tail);
        let texts = found.iter().map(|&index| self.parts[index].text);
        Added {
            spacing,
            texts: texts.collect(),
        }
    }
}

/// Sections only one side has, in its order, and the blank lines that side has before them.
pub(super) struct Added<'a> {
    pub spacing: &'a str,
    pub texts: Vec<&'a str>,
}
