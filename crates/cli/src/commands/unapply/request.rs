//! What the user asked `ctxm unapply` for, and which of the project's templates that names.

use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::unapply::{pin_after, UnapplyError};

use crate::cli::UnapplyArguments;
use crate::commands::update::review::names;
use crate::error::CliError;

/// What the user asked to unapply.
pub(super) enum Request {
    /// Every template of the project, every file of it: 0.6's one template.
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

    /// The template the request names in `before`: the one asked for, the project's only one,
    /// or the file's first template.
    pub(super) fn template_in(&self, before: &History) -> Result<AppliedTemplate, CliError> {
        let templates = before.templates.as_slice();
        let named = |name: &str| templates.iter().find(|template| template.name == name);
        let found = match self {
            Self::Everything if templates.len() > 1 => return Err(several_templates(templates)),
            Self::Everything => templates.first(),
            Self::Template(name) => Some(named(name).ok_or_else(|| not_applied(name))?),
            Self::File(path) | Self::TakeOriginal(path) => before
                .file(path)
                .and_then(|file| named(file.first_template()))
                .or(templates.first()),
        };
        Ok(found.expect("a project's history lists a template").clone())
    }

    /// Whether the request takes one template out and leaves others in the project.
    pub(super) fn leaves_others(&self, before: &History) -> bool {
        matches!(self, Self::Template(name) if pin_after(before, name).is_some())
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

/// Taking every template out at once is not planned yet: one at a time is.
fn several_templates(templates: &[AppliedTemplate]) -> CliError {
    CliError::Failed(format!(
        "several templates are applied to this project ({}); take them out one at a time with \
         `ctxm unapply --template <name>`; nothing was written",
        names(templates)
    ))
}
