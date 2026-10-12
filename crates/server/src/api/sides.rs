//! The diff of a change, from the file before (`a/`, or `/dev/null` for a new file) to what is
//! written (`b/`, or `/dev/null` for a removed file): the lines the CLI's review prints on `d` and
//! `ctxm diff --incoming` prints (`crates/cli/src/commands/apply/question.rs`), made by the core's
//! `local_diff`.

use ctxm_core::library::escaped;
use ctxm_core::status::{local_diff, Comparison, Current};

/// Both sides of a change; `None` for an absent one.
pub struct Sides<'a> {
    pub path: &'a str,
    pub before: Option<&'a [u8]>,
    pub after: Option<&'a [u8]>,
}

impl Sides<'_> {
    pub fn diff(&self) -> Vec<String> {
        if self.before.is_none() && self.after.is_none() {
            return Vec::new();
        }
        let comparison = Comparison {
            path: self.path.to_string(),
            rendered: self.before.unwrap_or_default().to_vec(),
            current: self
                .after
                .map_or(Current::Missing, |bytes| Current::Bytes(bytes.to_vec())),
        };
        let mut lines = local_diff(&comparison);
        if self.before.is_none() {
            from_nothing(&mut lines, &escaped(self.path));
        }
        lines
    }
}

/// A created file had no old side: `ctxm diff` names that `/dev/null`.
fn from_nothing(lines: &mut [String], path: &str) {
    let Some(first) = lines.first_mut() else {
        return;
    };
    let old_name = format!("a/{path}");
    if let Some(rest) = first.strip_prefix(&format!("--- {old_name}")) {
        *first = format!("--- /dev/null{rest}");
    } else if let Some(rest) = first.strip_prefix(&format!("Binary files {old_name}")) {
        *first = format!("Binary files /dev/null{rest}");
    }
}

#[cfg(test)]
mod tests;
