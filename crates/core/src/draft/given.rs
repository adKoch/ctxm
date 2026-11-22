//! Values given with one apply of the draft (`ctxm apply --var`; REQ-011 §2; owner, 2026-11-20:
//! they join the draft's values for the plan, its identifier and the lock, and the stored draft
//! is never written). The rule of which value wins lives here, so every entry point plans alike.

use super::error::DraftError;
use super::model::Draft;
use crate::library::problem_with;

impl Draft {
    /// The draft as one apply plans it with the values `given` for that apply, in the order they
    /// were given: each wins over the draft's value of the same name, and a later one over an
    /// earlier one. A name no template could reach is refused as a given value's
    /// (`InvalidGivenValue`), so the message never blames the draft.
    pub fn with_given_values(mut self, given: &[(String, String)]) -> Result<Self, DraftError> {
        for (name, value) in given {
            check_given_name(name)?;
            self.values.insert(name.clone(), value.clone());
        }
        Ok(self)
    }
}

fn check_given_name(name: &str) -> Result<(), DraftError> {
    match problem_with(name) {
        Some(problem) => Err(DraftError::InvalidGivenValue {
            name: name.to_string(),
            problem,
        }),
        None => Ok(()),
    }
}
