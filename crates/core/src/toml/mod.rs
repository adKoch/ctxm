//! TOML handler: tables and keys are the unit of merge, comments and layout stay (ADR-006).
//! `toml_edit` parses and writes the files, so what the fragment does not touch is kept as it was.

mod combine;
mod conflict;
mod items;
mod line_ending;
mod three_way;

#[cfg(test)]
mod tests;

use toml_edit::DocumentMut;

use crate::byte_order_mark;
use crate::handler::{
    Combination, Combined, ContentProblem, ContentSource, FormatHandler, HandlerError, WarningKind,
};
use crate::merge::{merge_lines, MergeOutcome};
use crate::merge_type::MergeType;
use combine::{add_missing, Clash};
use line_ending::restore;

#[derive(Debug, Default)]
pub struct TomlHandler;

impl TomlHandler {
    pub fn new() -> Self {
        Self
    }

    /// `toml-merge` adds the fragment's missing keys; `toml-override` also takes the fragment's
    /// value where both have a key (ADR-011).
    fn merge_keys(&self, combination: &Combination, clash: Clash) -> Combined {
        match merged_content(combination, clash) {
            Ok(content) => Combined::changed(content),
            Err(source) => Combined::unreadable(combination, source, ContentProblem::InvalidToml),
        }
    }
}

/// `Err` names the input that is not valid TOML: the file is then left as it is.
fn merged_content(combination: &Combination, clash: Clash) -> Result<Vec<u8>, ContentSource> {
    let (original, mut existing) = parse(combination.existing).ok_or(ContentSource::Existing)?;
    let (_, fragment) = parse(combination.fragment).ok_or(ContentSource::Fragment)?;
    add_missing(existing.as_table_mut(), fragment.as_table(), clash);
    Ok(restore(original, existing.to_string()).into_bytes())
}

fn parse(bytes: &[u8]) -> Option<(&str, DocumentMut)> {
    let text = std::str::from_utf8(bytes).ok()?;
    Some((text, text.parse().ok()?))
}

impl FormatHandler for TomlHandler {
    fn name(&self) -> &'static str {
        "toml"
    }

    /// With no merge type set, an existing TOML target is toml-merged (ADR-003, ADR-011).
    fn combine(&self, combination: &Combination) -> Result<Combined, HandlerError> {
        match combination.merge_type {
            None | Some(MergeType::TomlMerge) => {
                Ok(self.merge_keys(combination, Clash::KeepExisting))
            }
            Some(MergeType::TomlOverride) => Ok(self.merge_keys(combination, Clash::UseFragment)),
            Some(MergeType::Replace) => Ok(Combined::changed(combination.fragment.to_vec())),
            Some(MergeType::SkipIfExists) => Ok(Combined::unchanged(
                combination,
                WarningKind::SkippedExisting,
            )),
            Some(other) => Err(HandlerError::unsupported(self.name(), combination, other)),
        }
    }

    fn merge(&self, base: &str, ours: &str, theirs: &str) -> MergeOutcome {
        byte_order_mark::merge_unmarked(base, ours, theirs, merge_keys_or_lines)
    }
}

/// Key by key when all three are valid TOML, otherwise line by line.
fn merge_keys_or_lines(base: &str, ours: &str, theirs: &str) -> MergeOutcome {
    three_way::merge(base, ours, theirs).unwrap_or_else(|| merge_lines(base, ours, theirs))
}
