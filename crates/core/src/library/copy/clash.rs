//! Clashes between a copied and a followed source (ADR-017): both set the same variable, or the
//! same fragment and target. Refusing them keeps ADR-003's override rule (own entries beat linked
//! ones) from ever changing what the order of the sources shows.

use std::collections::HashSet;

use super::compose::ComposeSource;
use super::ComposeError;
use crate::library::{FlatEntry, Flattened};

/// A source with what it brings, flattened on its own.
pub(super) struct Part<'a> {
    pub source: &'a ComposeSource,
    pub flattened: Flattened,
}

/// What makes two entries the same entry when flattening: fragment and target.
pub(super) type Key<'a> = (&'a str, &'a str);

pub(super) fn key(entry: &FlatEntry) -> Key<'_> {
    (entry.fragment.as_str(), entry.target.as_str())
}

/// Refuses the first clash: copied sources in order, each against the followed ones in order;
/// entries before variables.
pub(super) fn check_clashes(parts: &[Part<'_>]) -> Result<(), ComposeError> {
    for copied in parts.iter().filter(|part| !part.source.follow) {
        for followed in parts.iter().filter(|part| part.source.follow) {
            check_entries(copied, followed)?;
            check_variables(copied, followed)?;
        }
    }
    Ok(())
}

fn check_entries(copied: &Part<'_>, followed: &Part<'_>) -> Result<(), ComposeError> {
    let followed_keys: HashSet<Key<'_>> = followed.flattened.entries.iter().map(key).collect();
    let shared = copied
        .flattened
        .entries
        .iter()
        .find(|entry| followed_keys.contains(&key(entry)));
    match shared {
        Some(entry) => Err(ComposeError::EntryClash {
            fragment: entry.fragment.clone(),
            target: entry.target.clone(),
            copied: copied.source.template.clone(),
            followed: followed.source.template.clone(),
        }),
        None => Ok(()),
    }
}

fn check_variables(copied: &Part<'_>, followed: &Part<'_>) -> Result<(), ComposeError> {
    let shared = copied
        .flattened
        .variables
        .keys()
        .find(|name| followed.flattened.variables.contains_key(*name));
    match shared {
        Some(variable) => Err(ComposeError::VariableClash {
            variable: variable.clone(),
            copied: copied.source.template.clone(),
            followed: followed.source.template.clone(),
        }),
        None => Ok(()),
    }
}
