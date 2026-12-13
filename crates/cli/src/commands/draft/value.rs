//! The steps that set and remove a value on the draft (project-wide by default, or scoped to one
//! template instance with `--template` and optional `-p`/`--preset`). Like the other edits they
//! store the draft with `compose_draft`, whose check refuses a name no template could reach or a
//! reserved one.

use ctxm_core::history::TemplateInstance;
use ctxm_core::library::escaped;

use super::arguments::{DraftRemoveVarArguments, DraftSetVarArguments};
use super::edit::{current, store};
use super::refused;
use crate::commands::named::parse_instance_label;
use crate::commands::open_library;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;

/// Sets the value of a variable, replacing the one the draft (or instance) holds.
pub fn set(
    arguments: &DraftSetVarArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let target = target_instance(arguments.template.as_deref(), &arguments.presets)?;
    let (name, value) = &arguments.assignment;
    let library = open_library(environment, output)?;
    let mut draft = current(&library)?;
    draft
        .set_var(target.as_ref(), name.clone(), value.clone())
        .map_err(refused)?;
    store(&draft, output)
}

pub fn remove(
    arguments: &DraftRemoveVarArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let target = target_instance(arguments.template.as_deref(), &arguments.presets)?;
    let library = open_library(environment, output)?;
    let mut draft = current(&library)?;
    let removed = draft
        .remove_var(target.as_ref(), &arguments.name)
        .map_err(refused)?;
    if !removed {
        return Err(missing_value(&arguments.name, target.as_ref()));
    }
    store(&draft, output)
}

fn target_instance(
    template: Option<&str>,
    presets: &[String],
) -> Result<Option<TemplateInstance>, CliError> {
    template
        .map(|text| parse_instance_label(text, presets))
        .transpose()
}

fn missing_value(name: &str, target: Option<&TemplateInstance>) -> CliError {
    match target {
        Some(instance) => refused(format!(
            "the draft holds no value for `{}` on `{}`",
            escaped(name),
            escaped(&instance.label())
        )),
        None => refused(format!("the draft holds no value for `{}`", escaped(name))),
    }
}
