//! Which templates `ctxm update` moves and to which pin, read from its arguments: every
//! template to its latest, or the one named alone, to its latest, a version or a commit
//! (REQ-010 §2.6, A1.3, A1.4). The core decides whether the version or the commit exists.

use ctxm_core::history::{AppliedTemplate, TemplateInstance};
use ctxm_core::update::{UpdateScope, UpdateTo};

use crate::commands::named::Named;
use crate::commands::UpdateArguments;
use crate::error::CliError;

/// The template instances an update moves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Moves {
    Every,
    One {
        instance: TemplateInstance,
        to: UpdateTo,
    },
}

impl Moves {
    /// Reads `[<template>[(p1,p2)][@<version>]] [-p <presets>] [--commit <id>]`; a version and a
    /// commit together, malformed/combined presets, or a refused name is an error and nothing is
    /// planned.
    pub fn read(arguments: &UpdateArguments) -> Result<Self, CliError> {
        let Some(text) = &arguments.template else {
            return Ok(Self::Every);
        };
        let named = Named::read(text, &arguments.presets, arguments.commit.as_deref())?;
        Ok(Self::One {
            instance: named.instance,
            to: named.to,
        })
    }

    pub fn scope(&self) -> UpdateScope {
        match self {
            Self::Every => UpdateScope::Every,
            Self::One { to, .. } => UpdateScope::Only(to.clone()),
        }
    }

    /// The template instances of `all` this update moves: every one, or the one named.
    pub fn among(&self, all: &[AppliedTemplate]) -> Vec<AppliedTemplate> {
        match self {
            Self::Every => all.to_vec(),
            Self::One { instance, .. } => matching(all, instance).into_iter().cloned().collect(),
        }
    }
}

/// The applied template instance matching `target`, if the project has it.
pub fn matching<'a>(
    all: &'a [AppliedTemplate],
    target: &TemplateInstance,
) -> Option<&'a AppliedTemplate> {
    all.iter().find(|applied| applied.matches_instance(target))
}

#[cfg(test)]
mod tests;
