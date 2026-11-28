//! A template as the user names it on the command line: `<template>[@<version>]` with an
//! optional `--commit <id>` (REQ-010 A1.3, A1.4). `apply`, `draft add` and `update` read it the
//! same way, and refuse a name the library lacks the same way; the core decides whether the
//! version or the commit exists.

use std::fmt::Display;

use ctxm_core::apply::{choose_pin, ApplyError};
use ctxm_core::history::{AppliedTemplate, TemplatePin};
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

    /// The core's refusal of the plan, led by why the name was read as a name when the library
    /// lacks the template the user named.
    pub fn refused(&self, error: &ApplyError) -> CliError {
        planning_refused(&self.at_sign_hint_for(error), error)
    }

    /// The hint only where it applies: the template the user named is missing, not one it links.
    fn at_sign_hint_for(&self, error: &ApplyError) -> String {
        match error {
            ApplyError::Library(LibraryError::UnknownTemplate {
                template,
                linked_from: None,
            }) if *template == self.name => at_sign_hint(&self.name),
            _ => String::new(),
        }
    }
}

/// The one refusal of an apply-family plan (`apply`, `draft add`, `update`): the hint, the core's
/// text, then the CLI's note that nothing was written, once at the end. A text of several lines
/// (a render failure lists each error) gets the note on a line of its own.
pub fn planning_refused(hint: &str, error: &dyn Display) -> CliError {
    let text = error.to_string();
    let separator = if text.contains('\n') { "\n" } else { "; " };
    CliError::Failed(format!("{hint}{text}{separator}nothing was written"))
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

/// `coding@2.1-b` for a template pinned to a version, the bare name for a commit pin: the commit
/// is named beside it, so a version never hides which library state is read.
pub fn named_at_pin(applied: &AppliedTemplate) -> String {
    match applied.pin.version() {
        Some(version) => format!("{}@{version}", escaped(&applied.name)),
        None => escaped(&applied.name),
    }
}

#[cfg(test)]
mod tests;
