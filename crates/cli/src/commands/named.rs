//! A template as the user names it on the command line: `<template>[@<version>]` with an
//! optional `--commit <id>` (REQ-010 A1.3, A1.4). `apply`, `draft add` and `update` read it the
//! same way, and refuse a name the library lacks the same way; the core decides whether the
//! version or the commit exists.

use std::fmt::Display;

use ctxm_core::apply::ApplyError;
use ctxm_core::history::{AppliedTemplate, TemplatePin};
use ctxm_core::library::{
    check_preset_list, escaped, parse_preset_list, LibraryError, TemplateReference, Version,
};
use ctxm_core::update::UpdateTo;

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

    /// The core's refusal, led by why a name with `@` was read as a name when the library lacks
    /// the template the user named, and the CLI's note that nothing was written.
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

/// A template reference and its ordered preset list, parsed from `<template>[@<version>]` or
/// `<template>(p1,p2)[@<version>]` plus optional `-p`/`--preset` flags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateWithPresets {
    pub reference: TemplateReference,
    pub presets: Vec<String>,
}

impl TemplateWithPresets {
    /// Parses `<template>[@<version>]` or `<template>(p1,p2)[@<version>]` alongside `-p`/`--preset`
    /// flags, refusing combining shorthand with flags, malformed parentheses, invalid preset names,
    /// empty lists, or duplicate presets.
    pub fn parse(text: &str, flag_presets: &[String]) -> Result<Self, CliError> {
        let (base, version) = split_version(text);
        let (name, shorthand) = split_shorthand(base)?;
        let presets = combine_presets(shorthand, flag_presets)?;
        let reference = match version {
            Some(version) => TemplateReference::at(name, version)?,
            None => TemplateReference::parse(name)?,
        };
        Ok(Self { reference, presets })
    }
}

fn split_version(text: &str) -> (&str, Option<Version>) {
    let Some((name, last)) = text.rsplit_once('@') else {
        return (text, None);
    };
    match Version::parse(last) {
        Ok(version) => (name, Some(version)),
        Err(_) => (text, None),
    }
}

fn split_shorthand(base: &str) -> Result<(&str, Option<Vec<String>>), CliError> {
    if !base.contains(['(', ')']) {
        return Ok((base, None));
    }
    let Some((name, rest)) = base.split_once('(') else {
        return Err(malformed_shorthand(base));
    };
    let Some(inner) = rest.strip_suffix(')') else {
        return Err(malformed_shorthand(base));
    };
    let presets = parse_preset_list(inner).map_err(|error| CliError::Failed(error.to_string()))?;
    Ok((name, Some(presets)))
}

fn malformed_shorthand(base: &str) -> CliError {
    CliError::Failed(format!(
        "malformed preset shorthand in `{}`: expected `<template>(<preset>,...)`",
        escaped(base)
    ))
}

fn combine_presets(
    shorthand: Option<Vec<String>>,
    flag_presets: &[String],
) -> Result<Vec<String>, CliError> {
    if shorthand.is_some() && !flag_presets.is_empty() {
        return Err(CliError::Failed(
            "cannot combine preset shorthand `template(preset,...)` with `-p`/`--preset`"
                .to_string(),
        ));
    }
    if let Some(presets) = shorthand {
        return Ok(presets);
    }
    if flag_presets.is_empty() {
        return Ok(Vec::new());
    }
    let mut all = Vec::new();
    for item in flag_presets {
        all.extend(parse_preset_list(item).map_err(|error| CliError::Failed(error.to_string()))?);
    }
    check_preset_list(&all).map_err(|error| CliError::Failed(error.to_string()))?;
    Ok(all)
}

#[cfg(test)]
mod tests;
