//! What the user asked `ctxm unapply` for, and which of the project's templates that names.

use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::unapply::{pin_after, UnapplyError};

use crate::commands::UnapplyArguments;
use crate::error::CliError;

/// What the user asked to unapply.
pub(super) enum Request {
    /// Every template of the project, every file of it, in one plan (REQ-009 §2.2).
    Everything,
    /// One template; the others stay.
    Template(String),
    File(String),
    TakeOriginal(String),
}

impl Request {
    pub(super) fn of(arguments: &UnapplyArguments) -> Result<Self, CliError> {
        if let Some(name) = &arguments.template {
            return Ok(Self::Template(name.clone()));
        }
        match (&arguments.file, arguments.take_original) {
            (None, false) => Ok(Self::Everything),
            (Some(file), false) => Ok(Self::File(file.clone())),
            (Some(file), true) => Ok(Self::TakeOriginal(file.clone())),
            (None, true) => Err(no_file_to_take()),
        }
    }

    /// The templates the request names in `before`: every one, the one asked for, or the file's
    /// first template.
    pub(super) fn templates_in(&self, before: &History) -> Result<Vec<AppliedTemplate>, CliError> {
        let templates = before.templates.as_slice();
        let named = |name: &str| templates.iter().find(|template| template.name == name);
        let found = match self {
            Self::Everything => return Ok(templates.to_vec()),
            Self::Template(name) => Some(named(name).ok_or_else(|| not_applied(name))?),
            Self::File(path) | Self::TakeOriginal(path) => before
                .file(path)
                .and_then(|file| named(file.first_template()))
                .or(templates.first()),
        };
        Ok(vec![found
            .expect("a project's history lists a template")
            .clone()])
    }

    /// The template the request takes out when it leaves others in the project.
    pub(super) fn leaves_others(&self, before: &History) -> Option<AppliedTemplate> {
        let Self::Template(name) = self else {
            return None;
        };
        pin_after(before, name)?;
        let mut templates = before.templates.iter();
        templates.find(|template| &template.name == name).cloned()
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
