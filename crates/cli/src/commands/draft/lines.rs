//! A previewed file's lines with where each comes from (`LineMark`, REQ-009 §2.4–2.5): what the
//! plain text and the porcelain of `draft show` both print, so they cannot disagree.

use ctxm_core::apply::LineMark;
use ctxm_core::library::OWN_LAYER;

/// Where a line of the result comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin<'a> {
    /// A template's fragment, by the template's name.
    Template(&'a str),
    /// The project's own layer.
    Own,
    /// The line was in the file on disk already.
    Existing,
}

impl<'a> Origin<'a> {
    pub fn of(mark: &'a LineMark) -> Self {
        match mark {
            LineMark::Existing => Self::Existing,
            LineMark::Layer(source) if source == OWN_LAYER => Self::Own,
            LineMark::Layer(source) => Self::Template(source),
        }
    }

    /// The porcelain's source field: the template's name, the lock's `.` for the project's own
    /// layer (never a template name), empty for a line already in the file.
    pub fn source(self) -> &'a str {
        match self {
            Self::Template(name) => name,
            Self::Own => OWN_LAYER,
            Self::Existing => "",
        }
    }
}

/// One line of a previewed file, numbered from 1, without its line break.
#[derive(Debug, PartialEq, Eq)]
pub struct MarkedLine<'a> {
    pub number: usize,
    pub origin: Origin<'a>,
    pub text: &'a str,
}

/// The content's lines, split after `\n` as the marks are (a last line without one counts), each
/// with its mark; a line the marks do not reach counts as already in the file.
pub fn marked_lines<'a>(content: &'a str, marks: &'a [LineMark]) -> Vec<MarkedLine<'a>> {
    let lines = content.split_inclusive('\n').enumerate();
    let marked = lines.map(|(index, line)| MarkedLine {
        number: index + 1,
        origin: marks.get(index).map_or(Origin::Existing, Origin::of),
        text: without_line_break(line),
    });
    marked.collect()
}

fn without_line_break(line: &str) -> &str {
    let line = line.strip_suffix('\n').unwrap_or(line);
    line.strip_suffix('\r').unwrap_or(line)
}

/// Every origin of the file's lines, each once, in the order they first occur.
pub fn origins(marks: &[LineMark]) -> Vec<Origin<'_>> {
    let mut found: Vec<Origin> = Vec::new();
    for origin in marks.iter().map(Origin::of) {
        if !found.contains(&origin) {
            found.push(origin);
        }
    }
    found
}
