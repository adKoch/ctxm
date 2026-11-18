//! Where each line of a combined file comes from (REQ-009 §2.4, §2.5; ADR-022 §5). The marks are
//! worked out around the format handlers, not inside them: after each fragment the file before is
//! aligned with the file after, line by line. A line found in both keeps its mark; any other line
//! is the fragment's. So every merge type is marked the same way and no handler changes.

use diffy::{DiffOptions, Line};

use crate::byte_order_mark::split_bytes;
use crate::library::OWN_LAYER;

use super::targets::Target;

/// Where one line of a planned file comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineMark {
    /// The line was in the file before the apply.
    Existing,
    /// A fragment put it there: the template's real name (a linked template's own name), or
    /// `OWN_LAYER` for the project's own layer.
    Layer(String),
}

impl LineMark {
    /// Whether the line comes from the project's own layer.
    pub fn is_own(&self) -> bool {
        matches!(self, Self::Layer(source) if source == OWN_LAYER)
    }
}

/// The marks of one planned file, one per line in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileMarks {
    pub path: String,
    pub lines: Vec<LineMark>,
}

impl FileMarks {
    pub(crate) fn of(target: &Target) -> Self {
        Self {
            path: target.path.clone(),
            lines: target.marks.clone(),
        }
    }
}

/// Every line of `content` marked `mark`: a file a fragment created or replaced as a whole.
pub(crate) fn marked_alike(content: &[u8], mark: &LineMark) -> Vec<LineMark> {
    vec![mark.clone(); lines_of(content).count()]
}

/// The marks of `after`, a fragment marked `mark` combined onto `before`: lines found in both
/// keep their mark from `before_marks`, the others get `mark`.
pub(crate) fn carried(
    before: (&[u8], &[LineMark]),
    after: &[u8],
    mark: &LineMark,
) -> Vec<LineMark> {
    let (before, before_marks) = before;
    let (old, new) = (comparable(before), comparable(after));
    // With unlimited context the patch is one hunk listing every line, or none when nothing changed.
    let patch = DiffOptions::new()
        .set_context_len(usize::MAX)
        .create_patch_bytes(&old, &new);
    if patch.hunks().is_empty() {
        return before_marks.to_vec();
    }
    let lines = patch.hunks().iter().flat_map(|hunk| hunk.lines());
    aligned(lines, before_marks, mark)
}

/// Walks the aligned lines: a kept line takes the next mark of `before_marks`, a deleted one
/// drops it, an inserted one gets `mark`.
fn aligned<'a>(
    lines: impl Iterator<Item = &'a Line<'a, [u8]>>,
    before_marks: &[LineMark],
    mark: &LineMark,
) -> Vec<LineMark> {
    let mut kept = before_marks.iter();
    let mut marks = Vec::new();
    for line in lines {
        match line {
            Line::Context(_) => marks.extend(kept.next().cloned()),
            Line::Delete(_) => drop(kept.next()),
            Line::Insert(_) => marks.push(mark.clone()),
        }
    }
    marks
}

/// The lines of `content`, each with its line break; a last line without one counts too.
fn lines_of(content: &[u8]) -> impl Iterator<Item = &[u8]> {
    content.split_inclusive(|byte| *byte == b'\n')
}

/// `content` one line per line, compared without its line break, a trailing comma or a leading
/// byte-order mark: a handler that adds a missing final break, writes the file's line-break style,
/// puts a fragment after the file's mark or adds the comma before a new JSON member has not made
/// the file's own line its fragment's.
/// The mark is cut from the first line, not from the content, so a file holding only a mark still
/// has the one line its marks count.
fn comparable(content: &[u8]) -> Vec<u8> {
    let mut comparable = Vec::with_capacity(content.len() + 1);
    for (index, line) in lines_of(content).enumerate() {
        let line = if index == 0 {
            split_bytes(line).1
        } else {
            line
        };
        let line = line.strip_suffix(b"\n").unwrap_or(line);
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let line = line.strip_suffix(b",").unwrap_or(line);
        comparable.extend_from_slice(line);
        comparable.push(b'\n');
    }
    comparable
}
