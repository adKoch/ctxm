//! Why `ctxm apply` with no template refuses, in the user's words: no draft, a `--var` name the
//! core refuses, a `--yes` identifier the plan no longer has. Each leaves the project as it was.

use std::collections::BTreeMap;

use ctxm_core::draft::{Draft, DraftError, DraftPlan};
use ctxm_core::library::escaped;

use crate::commands::confirmation::shown_identifier;
use crate::commands::draft::values_shown;
use crate::error::CliError;

/// A `--yes` identifier that is not the plan's, and what the refusal says of the plan.
pub struct AnotherPlan<'a> {
    pub identifier: &'a str,
    pub plan: &'a DraftPlan,
    /// The draft as it was planned, the `--var` values joined.
    pub draft: &'a Draft,
    /// The `--var` values of this run.
    pub given: &'a [(String, String)],
}

impl AnotherPlan<'_> {
    /// REQ-009 §2a.2: the plan changed since it was shown, and the library moved when it did.
    /// The `--var` values are part of the plan (REQ-011 §2), so the refusal names them and its
    /// advice keeps them: a dry run without them would show yet another plan.
    pub fn refusal(&self) -> CliError {
        CliError::Failed(format!(
            "the plan changed since `--yes {}` was shown{}; nothing was written. {}",
            shown_identifier(self.identifier),
            self.library_moved(),
            self.advice()
        ))
    }

    fn library_moved(&self) -> String {
        let commit = escaped(&self.plan.commit);
        if self.plan.library_changed() {
            return format!(
                " (the library moved since the draft was made: it is planned at commit {commit} now)"
            );
        }
        if self.plan.commit != self.plan.draft_commit {
            return self.pinned_library_moved(&commit);
        }
        String::new()
    }

    /// Every template of the draft is pinned, so the files read nothing new, yet the plan's
    /// identifier holds the commit it is planned at (fail closed: a plan never matches another
    /// commit's identifier).
    fn pinned_library_moved(&self, commit: &str) -> String {
        format!(
            " (the library has a new commit since the draft was made, now {commit}: every template \
             of the draft is pinned, so it reads nothing new, but a plan's identifier holds the \
             commit it is planned at)"
        )
    }

    fn advice(&self) -> String {
        let given = self.given_values();
        if given.is_empty() {
            return "Run `ctxm apply --dry-run` again to review the new plan".to_string();
        }
        format!(
            "It is planned with the `--var` values {}: run `ctxm apply --dry-run` again with \
             the same `--var` to review the new plan",
            values_shown(&given)
        )
    }

    /// The values this run gave, as the plan holds them: the core settled which `--var` won.
    fn given_values(&self) -> BTreeMap<String, String> {
        let is_given = |name: &String| self.given.iter().any(|(given, _)| given == name);
        let planned = self.draft.values.iter();
        let given = planned.filter(|(name, _)| is_given(name));
        given
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect()
    }
}

/// A `--var` name the core refuses is named by the option that gave it: the draft does not hold
/// the value, so the core's words for a draft's value would point at the wrong place.
pub fn given_value_refused(error: DraftError) -> CliError {
    match error {
        DraftError::InvalidGivenValue { name, problem } => CliError::Failed(format!(
            "`--var {}` is refused: {problem}; nothing was written",
            escaped(&name)
        )),
        other => failed(other),
    }
}

/// Neither a template named nor a draft to apply.
pub fn no_draft() -> CliError {
    CliError::Failed(
        "there is no draft in this project to apply; name a template (`ctxm apply <template>`) or \
         make a draft (`ctxm draft add <template>`)"
            .to_string(),
    )
}

/// A core error, already escaped where it names a part.
pub fn failed(error: impl std::fmt::Display) -> CliError {
    CliError::Failed(error.to_string())
}
