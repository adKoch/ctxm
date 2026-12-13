//! Checks a draft before it is stored and after it is read: a committed draft is input from
//! outside the program, so it gets the checks a lock does (ADR-008).

use std::collections::{BTreeMap, BTreeSet};

use super::error::DraftError;
use super::model::{Draft, DraftInstance};
use crate::history::{
    is_in_history_folder, pin_problem, AppliedTemplate, FileChange, ProjectError, WritePlan,
};
use crate::library::{check_preset_list, check_relative, problem_with};

impl Draft {
    pub fn validate(&self) -> Result<(), DraftError> {
        check_instances(&self.instances)?;
        check_commit(&self.commit)?;
        check_values(&self.values)?;
        check_targets(self)
    }
}

/// Template names follow the lock's rule (`check_relative`), presets follow `[A-Za-z0-9_-]+`,
/// pins follow the lock's rule, and each `(template, presets)` pair appears at most once.
fn check_instances(instances: &[DraftInstance]) -> Result<(), DraftError> {
    let mut seen_instances = BTreeSet::new();
    let mut seen_labels = BTreeSet::new();
    for instance in instances {
        check_instance(instance)?;
        let label = instance.label();
        if !seen_instances.insert(instance.instance()) || !seen_labels.insert(label.clone()) {
            return Err(DraftError::DuplicateTemplate(label));
        }
    }
    Ok(())
}

fn check_instance(instance: &DraftInstance) -> Result<(), DraftError> {
    check_relative(&instance.name).map_err(|problem| DraftError::InvalidTemplate {
        name: instance.name.clone(),
        problem,
    })?;
    if !instance.presets.is_empty() {
        check_preset_list(&instance.presets).map_err(|problem| DraftError::InvalidPreset {
            template: instance.name.clone(),
            problem,
        })?;
    }
    if let Some(pin) = &instance.pin {
        if let Some(problem) = pin_problem(pin) {
            return Err(DraftError::InvalidPin {
                template: instance.name.clone(),
                problem,
            });
        }
    }
    check_values(&instance.values)
}

/// The commit the draft was made at is only shown and compared, never opened or recorded (a lock's
/// pin is held to `is_commit_id`), so any printable text without spaces fits.
fn check_commit(commit: &str) -> Result<(), DraftError> {
    if AppliedTemplate::is_pin_field(commit) {
        return Ok(());
    }
    Err(DraftError::InvalidCommit(commit.to_string()))
}

fn check_values(values: &BTreeMap<String, String>) -> Result<(), DraftError> {
    for name in values.keys() {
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
