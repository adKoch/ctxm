//! `ctxm templates` and `ctxm show <template>`.

use ctxm_core::library::{
    escaped, flatten, Library, LibraryStore, Release, Releases, TemplateName,
};

use super::open_library;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain;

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
    let flattened = flatten(Library::of(&library), template)?;
    let releases = Releases::of_template(&library, &TemplateName::parse(template)?)?;
    if output.is_porcelain() {
        let versions = porcelain_versions(template, &releases);
        porcelain::flattened(&flattened)
            .iter()
            .chain(&versions)
            .try_for_each(|line| output.line(line))?;
    } else {
        print_preview(&flattened.preview(), output)?;
        print_versions(&releases, output)?;
    }
    Ok(ExitStatus::Ok)
}

fn porcelain_versions(template: &str, releases: &Releases) -> Vec<String> {
    let version = |release: &Release| porcelain::version(template, release);
    releases.latest_first().iter().map(version).collect()
}

/// The versions, latest first, or `unreleased`. A version's text is grammar-checked and a
/// commit is hex, so neither needs escaping.
fn print_versions(releases: &Releases, output: &Output) -> Result<(), CliError> {
    if releases.latest().is_none() {
        return output.line("unreleased");
    }
    output.line("versions, latest first:")?;
    for release in releases.latest_first() {
        output.line(&format!(
            "  {} (commit {})",
            release.version, release.commit
        ))?;
    }
    Ok(())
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
