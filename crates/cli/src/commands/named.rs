//! A template as the user names it on the command line: `<template>[@<version>]` with an
//! optional `--commit <id>` (REQ-010 A1.3, A1.4). `apply`, `draft add` and `update` read it the
//! same way, and refuse a name the library lacks the same way; the core decides whether the
//! version or the commit exists.

use ctxm_core::apply::{choose_pin, ApplyError};
use ctxm_core::history::TemplatePin;
use ctxm_core::library::{escaped, Library, LibraryError, TemplateReference};
use ctxm_core::update::UpdateTo;
use ctxm_library_git::GitLibrary;

use crate::error::CliError;

/// The template's name and where the user wants it pinned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    pub name: String,
    pub to: UpdateTo,
}

impl Named {
    /// Reads `<template>[@<version>]` and `--commit`; a template name the library's rules refuse,
    /// or a version and a commit together, is an error and nothing is planned.
    pub fn read(text: &str, commit: Option<&str>) -> Result<Self, CliError> {
        let reference = TemplateReference::parse(text)?;
        let to = destination(&reference, commit)?;
        Ok(Self {
            name: reference.name().to_string(),
            to,
        })
    }

    /// The pin the core chooses for the template: a name the library lacks, a template never
    /// released, a version it has no release of and a commit it lacks are refused.
    pub fn chosen_pin(&self, library: &GitLibrary) -> Result<TemplatePin, CliError> {
        choose_pin(Library::of(library), &self.name, &self.to).map_err(|error| self.refused(&error))
    }

    /// The core's refusal, led by why a name with `@` was read as a name when the library lacks
    /// it, and the CLI's note that nothing was written.
    pub fn refused(&self, error: &ApplyError) -> CliError {
        let hint = match error {
            ApplyError::Library(LibraryError::UnknownTemplate { .. }) => at_sign_hint(&self.name),
            _ => String::new(),
        };
        CliError::Failed(format!("{hint}{error}; nothing was written"))
    }
}

/// Why `team@x` is read as a name: only what follows the last `@`, when it is a version, is one.
pub fn at_sign_hint(template: &str) -> String {
    if !template.contains('@') {
        return String::new();
    }
    format!(
        "`{}` is read as one name, as a name is read with a version only when what follows its \
         last `@` is a version: ",
        escaped(template)
    )
}

fn destination(reference: &TemplateReference, commit: Option<&str>) -> Result<UpdateTo, CliError> {
    match (reference.version(), commit) {
        (Some(_), Some(_)) => Err(CliError::Failed(
            "a template is named with a version or with a commit, not both: use `--commit` or \
             `@<version>`; nothing was written"
                .to_string(),
        )),
        (Some(version), None) => Ok(UpdateTo::Version(version.clone())),
        (None, Some(commit)) => Ok(UpdateTo::Commit(commit.to_string())),
        (None, None) => Ok(UpdateTo::Latest),
    }
}

/// A template at its pin as people read it, in every review and printout: `coding@2.0`, or
/// `nix (commit <c>)` for a commit pin.
pub fn pin_named(name: &str, pin: &TemplatePin) -> String {
    match pin {
        TemplatePin::Version { version, .. } => format!("{}@{version}", escaped(name)),
        TemplatePin::Commit(commit) => format!("{} (commit {})", escaped(name), escaped(commit)),
    }
}
