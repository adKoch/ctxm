//! What the user asked `ctxm unapply` for, and which of the project's template instances that
//! names.

use ctxm_core::history::{AppliedTemplate, History, TemplateInstance};
use ctxm_core::unapply::{pin_after_instance, UnapplyError};

use crate::commands::named::parse_instance_label;
use crate::commands::UnapplyArguments;
use crate::error::CliError;

/// What the user asked to unapply.
pub(super) enum Request {
    /// Every template of the project, every file of it, in one plan (REQ-009 §2.2).
    Everything,
    /// One template instance; the others stay.
    Template(TemplateInstance),
    File(String),
    TakeOriginal(String),
}

impl Request {
    pub(super) fn of(arguments: &UnapplyArguments) -> Result<Self, CliError> {
        if let Some(name) = &arguments.template {
            let instance = parse_instance_label(name, &arguments.presets)?;
            return Ok(Self::Template(instance));
        }
        match (&arguments.file, arguments.take_original) {
            (None, false) => Ok(Self::Everything),
            (Some(file), false) => Ok(Self::File(file.clone())),
            (Some(file), true) => Ok(Self::TakeOriginal(file.clone())),
            (None, true) => Err(no_file_to_take()),
        }
    }

    /// The template instances the request names in `before`: every one, the one asked for, or the
    /// file's first template.
    pub(super) fn templates_in(&self, before: &History) -> Result<Vec<AppliedTemplate>, CliError> {
        let templates = before.templates.as_slice();
        let found = match self {
            Self::Everything => return Ok(templates.to_vec()),
            Self::Template(target) => Some(resolve_target(before, target)?),
            Self::File(path) | Self::TakeOriginal(path) => before
                .file(path)
                .and_then(|file| {
                    let first = file.first_template();
                    templates.iter().find(|template| template.label() == first)
                })
                .or(templates.first()),
        };
        Ok(vec![found
            .expect("a project's history lists a template")
            .clone()])
    }

    /// The template instance the request takes out when it leaves others in the project.
    pub(super) fn leaves_others(&self, before: &History) -> Option<AppliedTemplate> {
        let Self::Template(target) = self else {
            return None;
        };
        pin_after_instance(before, target)?;
        before
            .templates
            .iter()
            .find(|template| template.matches_instance(target))
            .cloned()
    }
}

fn resolve_target<'a>(
    before: &'a History,
    target: &TemplateInstance,
) -> Result<&'a AppliedTemplate, CliError> {
    match before.resolve_instance(target) {
        Ok(Some(applied)) => Ok(applied),
        Ok(None) => Err(not_applied(&target.label())),
        Err(ambiguous) => Err(CliError::Failed(format!(
            "{ambiguous}; nothing was written"
        ))),
    }
}

fn no_file_to_take() -> CliError {
    CliError::Failed(
        "`--take-original` takes one file's original back: name the file, as in `ctxm unapply \
         --take-original <file>`; nothing was written"
            .to_string(),
    )
}

fn not_applied(name: &str) -> CliError {
    let refusal = UnapplyError::NotApplied(name.to_string());
    CliError::Failed(format!("{refusal}; nothing was written"))
}
