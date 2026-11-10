//! Line-based 3-way merge (`diffy`, ADR-009). Conflicts are marked and reported, never resolved
//! silently (ADR-004).

#[cfg(test)]
mod tests;
mod whole_file_conflict;

use crate::line_ending::LineEnding;

pub(crate) use whole_file_conflict::conflicted_by_lines;

/// `Conflicted` carries the text with conflict markers around both sides.
#[derive(Debug, PartialEq, Eq)]
pub enum MergeOutcome {
    Clean(String),
    Conflicted(String),
}

/// `ours` is the whole file: the markers take its line ending (ADR-006).
pub fn merge_lines(base: &str, ours: &str, theirs: &str) -> MergeOutcome {
    merge_lines_in([base, ours, theirs], line_ending_of(ours))
}

/// Base, ours and theirs of a part of a file (a Markdown section): the markers take `style`, the
/// whole file's line ending, as a part may hold no line break of its own.
pub(crate) fn merge_lines_in(sides: [&str; 3], style: LineEnding) -> MergeOutcome {
    let [base, ours, theirs] = sides;
    match diffy::merge(base, ours, theirs) {
        Ok(merged) => MergeOutcome::Clean(merged),
        Err(_) => MergeOutcome::Conflicted(conflict_on_own_lines(sides, style)),
    }
}

/// The file's line ending: the style of its first line break, `\n` without one.
pub(crate) fn line_ending_of(file: &str) -> LineEnding {
    LineEnding::of_first_break(file.as_bytes()).unwrap_or(LineEnding::Lf)
}

/// `diffy` appends `||||||| original`, `=======` and `>>>>>>> theirs` straight after the side
/// before them, so a side whose last line has no final newline glues it to the marker, and it ends
/// every marker in `\n` (`conflict-markers.md`). So every line of the three texts is tagged first:
/// its line break `\n` becomes `<kept>\n`, and a last line `c` without one becomes `c<added>\n`.
/// Lines compare equal exactly as before, so the merge is the same. Afterwards a line without a tag
/// is a marker: markers, and the line break an `added` line needs before one, end in `style`
/// (ADR-006); an `added` ending the whole text goes, giving the side's bytes back.
fn conflict_on_own_lines(sides: [&str; 3], style: LineEnding) -> String {
    let [base, ours, theirs] = sides;
    let Some(tags) = Tags::absent_from(&sides) else {
        return diffy::merge(base, ours, theirs).unwrap_or_else(|marked| marked);
    };
    let marked = match diffy::merge(&tags.tag(base), &tags.tag(ours), &tags.tag(theirs)) {
        Ok(merged) | Err(merged) => merged,
    };
    tags.untag(&marked, style)
}

/// Two private-use characters none of the texts holds, so a tag is never the user's: `kept` ends
/// a line with its own break, `added` a last line without one.
struct Tags {
    kept: char,
    added: char,
}

impl Tags {
    fn absent_from(texts: &[&str]) -> Option<Self> {
        let mut free = ('\u{e000}'..='\u{f8ff}')
            .filter(|candidate| texts.iter().all(|text| !text.contains(*candidate)));
        let (kept, added) = (free.next()?, free.next()?);
        Some(Self { kept, added })
    }

    fn tag(&self, text: &str) -> String {
        let mut tagged = text.replace('\n', &format!("{}\n", self.kept));
        if !text.is_empty() && !text.ends_with('\n') {
            tagged.push(self.added);
            tagged.push('\n');
        }
        tagged
    }

    /// Each side's own bytes back; a line without a tag is a marker and ends in `style`.
    fn untag(&self, marked: &str, style: LineEnding) -> String {
        let mut text = String::with_capacity(marked.len());
        let mut lines = marked.split_inclusive('\n').peekable();
        while let Some(line) = lines.next() {
            let body = line.strip_suffix('\n').unwrap_or(line);
            if let Some(own) = body.strip_suffix(self.kept) {
                text.push_str(own);
                text.push('\n');
            } else if let Some(own) = body.strip_suffix(self.added) {
                text.push_str(own);
                let before_marker = lines.peek().is_some();
                text.push_str(if before_marker {
                    style.break_after(own.as_bytes())
                } else {
                    ""
                });
            } else {
                text.push_str(body);
                text.push_str(if body == line { "" } else { style.as_str() });
            }
        }
        text
    }
}
