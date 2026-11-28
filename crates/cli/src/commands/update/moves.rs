//! Which templates `ctxm update` moves and to which pin, read from its arguments: every
//! template to its latest, or the one named alone, to its latest, a version or a commit
//! (REQ-010 §2.6, A1.3, A1.4). The core decides whether the version or the commit exists.

use ctxm_core::history::AppliedTemplate;
use ctxm_core::update::{UpdateScope, UpdateTo};

use crate::cli::UpdateArguments;
use crate::commands::apply::named::Named;
use crate::error::CliError;

/// The templates an update moves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Moves {
    Every,
    One { template: String, to: UpdateTo },
}

impl Moves {
    /// Reads `[<template>[@<version>]] [--commit <id>]`; a version and a commit together, or a
    /// template name the library's rules refuse, is an error and nothing is planned.
    pub fn read(arguments: &UpdateArguments) -> Result<Self, CliError> {
        let Some(text) = &arguments.template else {
            return Ok(Self::Every);
        };
        let named = Named::read(text, arguments.commit.as_deref())?;
        Ok(Self::One {
            template: named.name,
            to: named.to,
        })
    }

    pub fn scope(&self) -> UpdateScope {
        match self {
            Self::Every => UpdateScope::Every,
            Self::One { to, .. } => UpdateScope::Only(to.clone()),
        }
    }

    /// The templates of `all` this update moves: every one, or the one named.
    pub fn among(&self, all: &[AppliedTemplate]) -> Vec<AppliedTemplate> {
        match self {
            Self::Every => all.to_vec(),
            Self::One { template, .. } => named(all, template).into_iter().cloned().collect(),
        }
    }
}

/// The applied template called `name`, if the project has it.
pub fn named<'a>(all: &'a [AppliedTemplate], name: &str) -> Option<&'a AppliedTemplate> {
    all.iter().find(|applied| applied.name == name)
}

#[cfg(test)]
mod tests;
