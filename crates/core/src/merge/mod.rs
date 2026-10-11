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
        Err(marked) => MergeOutcome::Conflicted(marked),
    }
}
