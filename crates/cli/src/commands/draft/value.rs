//! The steps that set and remove a value on the draft. Like the other edits they store the draft
//! with `compose_draft`, whose check refuses a name no template could reach or a reserved one.

use ctxm_core::library::escaped;

use super::edit::{current, store};
use super::refused;
use crate::commands::open_library;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;

/// Sets the value of a variable, replacing the one the draft holds.
pub fn set(
    (name, value): &(String, String),
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let library = open_library(environment, output)?;
    let mut draft = current(&library)?;
    draft.values.insert(name.clone(), value.clone());
    store(&draft, output)
}

pub fn remove(
    name: &str,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let library = open_library(environment, output)?;
    let mut draft = current(&library)?;
    if draft.values.remove(name).is_none() {
        return Err(refused(format!(
            "the draft holds no value for `{}`",
            escaped(name)
        )));
    }
    store(&draft, output)
}
