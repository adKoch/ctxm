//! Checks a draft before it is stored and after it is read: a committed draft is input from
//! outside the program, so it gets the checks a lock does (ADR-008).

use std::collections::BTreeSet;

use super::error::DraftError;
use super::model::Draft;
use crate::history::{
    is_in_history_folder, pin_problem, AppliedTemplate, FileChange, ProjectError, WritePlan,
};
use crate::library::{check_relative, problem_with};

impl Draft {
    pub fn validate(&self) -> Result<(), DraftError> {
        check_templates(&self.templates)?;
        check_pins(self)?;
        check_commit(&self.commit)?;
        check_values(self)?;
        check_targets(self)
    }
}

/// Template names follow the lock's rule (`check_relative`); each is added once.
fn check_templates(templates: &[String]) -> Result<(), DraftError> {
    let mut seen = BTreeSet::new();
    for name in templates {
        check_relative(name).map_err(|problem| DraftError::InvalidTemplate {
            name: name.clone(),
            problem,
        })?;
        if !seen.insert(name.as_str()) {
            return Err(DraftError::DuplicateTemplate(name.clone()));
        }
    }
    Ok(())
}

/// Each pin of a listed template follows the rules a lock's pin is held to. A pin of a template
/// the draft does not list counts for nothing and is not stored (`format.rs`), so removing a
/// template needs no second edit, and its pin is not checked.
fn check_pins(draft: &Draft) -> Result<(), DraftError> {
    for (name, pin) in draft.listed_pins() {
        if let Some(problem) = pin_problem(pin) {
            let template = name.clone();
            return Err(DraftError::InvalidPin { template, problem });
        }
    }
    Ok(())
}

/// The commit the draft was made at is only shown and compared, never opened or recorded (a lock's
/// pin is held to `is_commit_id`), so any printable text without spaces fits.
fn check_commit(commit: &str) -> Result<(), DraftError> {
    if AppliedTemplate::is_pin_field(commit) {
        return Ok(());
    }
    Err(DraftError::InvalidCommit(commit.to_string()))
}

fn check_values(draft: &Draft) -> Result<(), DraftError> {
    for name in draft.values.keys() {
        if let Some(problem) = problem_with(name) {
            let name = name.clone();
            return Err(DraftError::InvalidValue { name, problem });
        }
    }
    Ok(())
}

/// The rules apply holds a template's targets to: a write plan's (canonical, distinct files with
/// case ignored, none the folder of another) and none inside `.ctxm/` (`compose_save`).
fn check_targets(draft: &Draft) -> Result<(), DraftError> {
    let mut targets = draft.own.iter().map(|fragment| fragment.target.as_str());
    let changes = targets.clone().map(FileChange::remove).collect();
    WritePlan::new(changes).map_err(refused_target)?;
    match targets.find(|target| is_in_history_folder(target)) {
        Some(target) => Err(DraftError::TargetInsideHistoryFolder(target.to_string())),
        None => Ok(()),
    }
}

fn refused_target(error: ProjectError) -> DraftError {
    match error {
        ProjectError::UnsafePath { path, problem } => DraftError::UnsafeTarget {
            target: path,
            problem,
        },
        ProjectError::DuplicatePath(path) => DraftError::DuplicateTarget(path),
        ProjectError::Overlap(path) => DraftError::TargetIsFolder(path),
        other => DraftError::Project(other),
    }
}
