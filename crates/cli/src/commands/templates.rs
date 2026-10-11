//! `ctxm templates` and `ctxm show <template>`.

use ctxm_core::library::{flatten, LibraryStore};

use super::open_library;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain;
use ctxm_core::library::escaped;

pub fn list(environment: &Environment, output: &Output) -> Result<ExitStatus, CliError> {
    let library = open_library(environment, output)?;
    for name in library.list_templates()? {
        output.line(&listed(&name, output))?;
    }
    Ok(ExitStatus::Ok)
}

pub fn show(
    template: &str,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let library = open_library(environment, output)?;
    let flattened = flatten(&library, template)?;
    if output.is_porcelain() {
        porcelain::flattened(&flattened)
            .iter()
            .try_for_each(|line| output.line(line))?;
    } else {
        print_preview(&flattened.preview(), output)?;
    }
    Ok(ExitStatus::Ok)
}

fn listed(name: &str, output: &Output) -> String {
    if output.is_porcelain() {
        porcelain::template(name)
    } else {
        escaped(name)
    }
}

/// The preview already escapes every name; only its first line, the heading, is painted.
fn print_preview(preview: &str, output: &Output) -> Result<(), CliError> {
    let (heading, entries) = preview.split_once('\n').unwrap_or((preview, ""));
    output.line(&output.stdout_style().bold(heading))?;
    if entries.is_empty() {
        return Ok(());
    }
    output.line(entries.trim_end())
}
