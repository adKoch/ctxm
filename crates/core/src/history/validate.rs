//! Checks a history before it is saved and after it is read: a committed `.ctxm/ctxm.lock` is
//! input from outside the program, so it gets the checks a template does (ADR-008).

use std::collections::{BTreeMap, BTreeSet};

use super::collision::{find_collision, Collision};
use super::error::HistoryError;
use super::layout::is_in_history_folder;
use super::model::{AppliedTemplate, History, ManagedFile};
use super::pin::{is_commit_id, is_full_commit_id, PinProblem, TemplatePin};
use crate::library::{check_preset_list, check_relative, problem_with, VariableProblem, OWN_LAYER};

impl AppliedTemplate {
    /// A source name or commit id, of the lock or a draft: printable ASCII without spaces, not
    /// empty, so it fits one TOML string and one line of a preview.
    pub(crate) fn is_pin_field(value: &str) -> bool {
        !value.is_empty() && value.chars().all(|c| c.is_ascii_graphic())
    }
}

impl History {
    pub fn validate(&self) -> Result<(), HistoryError> {
        check_variable_names(self)?;
        check_templates(&self.templates)?;
        check_files(self)?;
        check_folders(self)
    }
}

/// A project value and a kept template default both reach a fragment as a variable, so both
/// follow the variables' naming rule.
fn check_variable_names(history: &History) -> Result<(), HistoryError> {
    if let Some((name, problem)) = unusable_name(&history.values) {
        return Err(HistoryError::InvalidValue { name, problem });
    }
    match unusable_name(&history.defaults) {
        Some((name, problem)) => Err(HistoryError::InvalidDefault { name, problem }),
        None => Ok(()),
    }
}

/// The first name of `variables` no fragment could use, and why.
fn unusable_name(variables: &BTreeMap<String, String>) -> Option<(String, VariableProblem)> {
    let problem = |name: &String| Some((name.clone(), problem_with(name)?));
    variables.keys().find_map(problem)
}

fn check_templates(templates: &[AppliedTemplate]) -> Result<(), HistoryError> {
    let mut seen_instances = BTreeSet::new();
    let mut seen_labels = BTreeSet::new();
    for template in templates {
        check_template(template)?;
        let label = template.label();
        if !seen_instances.insert(template.instance()) || !seen_labels.insert(label.clone()) {
            return Err(HistoryError::Duplicate {
                kind: "template",
                name: label,
            });
        }
    }
    Ok(())
}

fn check_template(template: &AppliedTemplate) -> Result<(), HistoryError> {
    check_path(&template.name)?;
    check_pin(template)?;
    if !template.presets.is_empty() {
        check_preset_list(&template.presets).map_err(|problem| HistoryError::InvalidPreset {
            template: template.name.clone(),
            problem,
        })?;
    }
    if let Some((name, problem)) = unusable_name(&template.values) {
        return Err(HistoryError::InvalidValue { name, problem });
    }
    Ok(())
}

/// A file names the template instances it belongs to by canonical label, or the own layer by its
/// mark (`OWN_LAYER`), which no template can be named.
fn check_files(history: &History) -> Result<(), HistoryError> {
    let mut applied: BTreeSet<String> = history
        .templates
        .iter()
        .map(AppliedTemplate::label)
        .collect();
    applied.insert(OWN_LAYER.to_string());
    for file in &history.files {
        check_file(&applied, file)?;
    }
    match find_collision(history.files.iter().map(|file| file.path.as_str())) {
        None => Ok(()),
        Some(Collision::SameFile(name)) => Err(HistoryError::Duplicate { kind: "file", name }),
        Some(Collision::FileIsFolder(path)) => Err(HistoryError::FileIsFolder(path)),
    }
}

fn check_file(applied: &BTreeSet<String>, file: &ManagedFile) -> Result<(), HistoryError> {
    check_path(&file.path)?;
    if is_in_history_folder(&file.path) {
        return Err(HistoryError::InsideHistoryFolder(file.path.clone()));
    }
    if file.base_executable.is_some() && !file.has_base {
        let path = file.path.clone();
        let reason = "records the flag of a base it does not have";
        return Err(HistoryError::Inconsistent { path, reason });
    }
    check_file_templates(applied, file)
}

/// A file belongs to at least one template, each applied to the project and listed once.
fn check_file_templates(
    applied: &BTreeSet<String>,
    file: &ManagedFile,
) -> Result<(), HistoryError> {
    if file.templates.is_empty() {
        return Err(HistoryError::NoTemplate(file.path.clone()));
    }
    let mut seen = BTreeSet::new();
    for name in &file.templates {
        if !applied.contains(name.as_str()) {
            return Err(HistoryError::UnknownTemplate {
                file: file.path.clone(),
                template: name.clone(),
            });
        }
        if !seen.insert(name.as_str()) {
            let path = file.path.clone();
            let reason = "lists one of its templates twice";
            return Err(HistoryError::Inconsistent { path, reason });
        }
    }
    check_own_layer_last(file)
}

/// The own layer is flattened on top of every template, so it comes last.
fn check_own_layer_last(file: &ManagedFile) -> Result<(), HistoryError> {
    let before_last = &file.templates[..file.templates.len() - 1];
    if before_last.iter().any(|name| name == OWN_LAYER) {
        let path = file.path.clone();
        let reason = "lists the own layer before a template";
        return Err(HistoryError::Inconsistent { path, reason });
    }
    Ok(())
}

/// The folders an apply created: canonical, outside `.ctxm/`, each once, none a managed file.
/// Only an empty folder is ever removed, so a hostile lock cannot reach anything with content.
fn check_folders(history: &History) -> Result<(), HistoryError> {
    let mut seen = BTreeSet::new();
    for folder in &history.folders {
        check_path(folder)?;
        if is_in_history_folder(folder) {
            return Err(HistoryError::InsideHistoryFolder(folder.clone()));
        }
        if !seen.insert(folder.as_str()) {
            let name = folder.clone();
            return Err(HistoryError::Duplicate {
                kind: "folder",
                name,
            });
        }
        if history.file(folder).is_some() {
            let path = folder.clone();
            let reason = "is recorded as a folder and as a managed file";
            return Err(HistoryError::Inconsistent { path, reason });
        }
    }
    Ok(())
}

fn check_path(path: &str) -> Result<(), HistoryError> {
    check_relative(path).map_err(|problem| HistoryError::UnsafePath {
        path: path.to_string(),
        problem,
    })
}

/// The source and commit fit one line of a message; the commit then names a commit by its id,
/// and beside a version by its full id, the one the release named. A version pin's version was
/// read by the grammar already (`lock/convert.rs`).
fn check_pin(template: &AppliedTemplate) -> Result<(), HistoryError> {
    check_field(template, "source", &template.source)?;
    let commit = template.pin.commit();
    check_field(template, "commit", commit)?;
    match pin_problem(&template.pin) {
        None => Ok(()),
        Some(problem) => Err(HistoryError::InvalidPin {
            template: template.name.clone(),
            problem,
        }),
    }
}

pub(crate) fn pin_problem(pin: &TemplatePin) -> Option<PinProblem> {
    let commit = pin.commit().to_string();
    match pin {
        _ if !is_commit_id(&commit) => Some(PinProblem::NotACommitId(commit)),
        TemplatePin::Version { .. } if !is_full_commit_id(&commit) => {
            Some(PinProblem::NotAFullCommitId(commit))
        }
        TemplatePin::Version { .. } | TemplatePin::Commit(_) => None,
    }
}

fn check_field(
    template: &AppliedTemplate,
    field: &'static str,
    value: &str,
) -> Result<(), HistoryError> {
    if AppliedTemplate::is_pin_field(value) {
        return Ok(());
    }
    Err(HistoryError::InvalidField {
        template: template.name.clone(),
        field,
        value: value.to_string(),
    })
}
