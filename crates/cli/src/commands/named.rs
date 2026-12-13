//! A template instance as the user names it on the command line: `<template>[@<version>]` or
//! `<template>(p1,p2)[@<version>]` with optional `-p`/`--preset` and `--commit <id>` (REQ-010
//! A1.3, A1.4; REQ-014 §2–3). `apply`, `show`, `draft add` and `update` share this parser, built
//! on `ctxm_core::history::InstanceReference::parse`.

use std::fmt::Display;

use ctxm_core::apply::ApplyError;
use ctxm_core::history::{
    AppliedTemplate, InstanceParseError, InstanceReference, TemplateInstance, TemplatePin,
};
use ctxm_core::library::{
    check_preset_list, escaped, parse_preset_list, LibraryError, TemplateReference, Version,
};
use ctxm_core::update::UpdateTo;

use crate::error::CliError;

/// The template instance and where the user wants it pinned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    pub instance: TemplateInstance,
    pub to: UpdateTo,
}

impl Named {
    /// Reads `<template>[(p1,p2)][@<version>]`, `-p`/`--preset`, and `--commit`; a refused name,
    /// malformed or combined presets, or a version and a commit together is an error and nothing
    /// is planned.
    pub fn read(text: &str, presets: &[String], commit: Option<&str>) -> Result<Self, CliError> {
        let parsed = parse_instance_reference(text, presets)?;
        let to = destination(parsed.version.as_ref(), commit)?;
        Ok(Self {
            instance: parsed.instance,
            to,
        })
    }

    pub fn name(&self) -> &str {
        &self.instance.template
    }

    pub fn presets(&self) -> &[String] {
        &self.instance.presets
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
            }) if *template == self.instance.template => at_sign_hint(&self.instance.template),
            _ => String::new(),
        }
    }
}

/// Parses `<template>[(p1,p2)][@<version>]` alongside `-p`/`--preset` flags, refusing combining
/// shorthand with flags, malformed parentheses, invalid preset names, empty lists, or duplicates.
pub fn parse_instance_reference(
    text: &str,
    flag_presets: &[String],
) -> Result<InstanceReference, CliError> {
    let mut parsed = InstanceReference::parse(text).map_err(instance_parse_error)?;
    parsed.instance.presets = combine_presets(parsed.instance.presets, flag_presets)?;
    Ok(parsed)
}

/// Parses `<template>` or `<template>(p1,p2)` alongside `-p`/`--preset` flags (for commands that
/// do not take `@<version>`).
pub fn parse_instance_label(
    text: &str,
    flag_presets: &[String],
) -> Result<TemplateInstance, CliError> {
    let mut instance = TemplateInstance::parse_label(text).map_err(instance_parse_error)?;
    instance.presets = combine_presets(instance.presets, flag_presets)?;
    Ok(instance)
}

fn instance_parse_error(error: InstanceParseError) -> CliError {
    match error {
        InstanceParseError::InvalidTemplate { name, problem } => LibraryError::InvalidName {
            name,
            version: None,
            problem,
        }
        .into(),
        other => CliError::Failed(other.to_string()),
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

fn destination(version: Option<&Version>, commit: Option<&str>) -> Result<UpdateTo, CliError> {
    match (version, commit) {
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

/// A template instance at its pin as people read it: `coding@2.0`, `agent(claude)@1.0`, or
/// `nix (commit <c>)` for a commit pin.
pub fn pin_named(name: &str, pin: &TemplatePin) -> String {
    match pin {
        TemplatePin::Version { version, .. } => format!("{}@{version}", escaped(name)),
        TemplatePin::Commit(commit) => format!("{} (commit {})", escaped(name), escaped(commit)),
    }
}

/// `coding@2.1-b` or `agent(claude)@1.0` for a version pin, else the canonical instance label.
pub fn named_at_pin(applied: &AppliedTemplate) -> String {
    let label = applied.label();
    match applied.pin.version() {
        Some(version) => format!("{}@{version}", escaped(&label)),
        None => escaped(&label),
    }
}

/// A template reference and its ordered preset list (`ctxm show`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateWithPresets {
    pub reference: TemplateReference,
    pub presets: Vec<String>,
}

impl TemplateWithPresets {
    /// Parses `<template>[(p1,p2)][@<version>]` alongside `-p`/`--preset` flags.
    pub fn parse(text: &str, flag_presets: &[String]) -> Result<Self, CliError> {
        let parsed = parse_instance_reference(text, flag_presets)?;
        let name = &parsed.instance.template;
        let reference = match parsed.version {
            Some(version) => TemplateReference::at(name, version)?,
            None => TemplateReference::parse(name)?,
        };
        Ok(Self {
            reference,
            presets: parsed.instance.presets,
        })
    }
}

fn combine_presets(
    shorthand: Vec<String>,
    flag_presets: &[String],
) -> Result<Vec<String>, CliError> {
    if !shorthand.is_empty() && !flag_presets.is_empty() {
        return Err(CliError::Failed(
            "cannot combine preset shorthand `template(preset,...)` with `-p`/`--preset`"
                .to_string(),
        ));
    }
    if !shorthand.is_empty() || flag_presets.is_empty() {
        return Ok(shorthand);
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
