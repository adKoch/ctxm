//! The lines naming the files an `UpdatePlan` leaves conflicted, shared by every review of one:
//! an update, a template added to a project's templates, a template taken out of several.

use ctxm_core::library::escaped;
use ctxm_core::update::UpdatePlan;

/// The review's line: `2 files will be left with conflicts (marked CONFLICT): a.md, b.md.`;
/// `None` without any.
pub fn to_review(plan: &UpdatePlan) -> Option<String> {
    let conflicts = Conflicts::of(plan, "will be left with conflicts (marked CONFLICT)");
    conflicts.map(|conflicts| conflicts.line)
}

/// After the write: the files left conflicted and how to resolve them; `None` without any.
pub fn to_resolve(plan: &UpdatePlan) -> Option<String> {
    Conflicts::of(plan, "left with conflicts").map(Conflicts::with_resolve_hint)
}

/// Nothing written: the files whose conflicts are not resolved yet, and how to resolve them.
pub fn not_resolved_yet(plan: &UpdatePlan) -> Option<String> {
    Conflicts::of(plan, "with conflicts not resolved yet").map(Conflicts::with_resolve_hint)
}

/// The line naming the conflicted files, and whether it names only one.
struct Conflicts {
    line: String,
    one: bool,
}

impl Conflicts {
    /// `2 files <phrase>: a.md, b.md.`; `None` without any.
    fn of(plan: &UpdatePlan, phrase: &str) -> Option<Self> {
        let names: Vec<String> = plan
            .files()
            .iter()
            .filter(|file| file.conflicted)
            .map(|file| escaped(&file.path))
            .collect();
        let files = match names.len() {
            0 => return None,
            1 => "1 file".to_string(),
            count => format!("{count} files"),
        };
        Some(Self {
            line: format!("{files} {phrase}: {}.", names.join(", ")),
            one: names.len() == 1,
        })
    }

    fn with_resolve_hint(self) -> String {
        let them = if self.one { "it" } else { "them" };
        format!("{} Edit {them}, then run `ctxm resolve <file>`.", self.line)
    }
}

#[cfg(test)]
mod tests;
