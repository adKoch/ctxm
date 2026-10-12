//! Line-based 3-way merge (`diffy`, ADR-009). Conflicts are marked and reported, never resolved
//! silently (ADR-004).

#[cfg(test)]
mod tests;

/// `Conflicted` carries the text with conflict markers around both sides.
#[derive(Debug, PartialEq, Eq)]
pub enum MergeOutcome {
    Clean(String),
    Conflicted(String),
}

pub fn merge_lines(base: &str, ours: &str, theirs: &str) -> MergeOutcome {
    match diffy::merge(base, ours, theirs) {
        Ok(merged) => MergeOutcome::Clean(merged),
        Err(_) => MergeOutcome::Conflicted(conflict_on_own_lines(base, ours, theirs)),
    }
}

/// `diffy` appends `||||||| original`, `=======` and `>>>>>>> theirs` straight after the side
/// before them, so a side whose last line has no final newline glues it to the marker
/// (`conflict-markers.md`). Each such side gets a sentinel line end instead: `c` becomes
/// `c<sentinel>\n`. Lines compare equal exactly as before, so the merge is the same; afterwards a
/// sentinel before a marker becomes the line break the marker needs, and one at the end of the
/// text goes, giving the side's bytes back.
fn conflict_on_own_lines(base: &str, ours: &str, theirs: &str) -> String {
    let Some(sentinel) = sentinel_absent_from(&[base, ours, theirs]) else {
        return diffy::merge(base, ours, theirs).unwrap_or_else(|marked| marked);
    };
    let terminated = |text: &str| {
        if text.is_empty() || text.ends_with('\n') {
            text.to_owned()
        } else {
            format!("{text}{sentinel}\n")
        }
    };
    let marked = match diffy::merge(&terminated(base), &terminated(ours), &terminated(theirs)) {
        Ok(merged) | Err(merged) => merged,
    };
    let line_end = format!("{sentinel}\n");
    match marked.strip_suffix(&line_end) {
        Some(body) => body.replace(&line_end, "\n"),
        None => marked.replace(&line_end, "\n"),
    }
}

/// A private-use character none of the texts holds, so a sentinel line end is never the user's.
fn sentinel_absent_from(texts: &[&str]) -> Option<char> {
    ('\u{e000}'..='\u{f8ff}').find(|candidate| texts.iter().all(|text| !text.contains(*candidate)))
}
