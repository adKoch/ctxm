//! JSON handler (ADR-020): objects merge by key all the way down, arrays take the fragment's
//! missing entries. Only what the fragment adds or overrides is written; the rest of the file keeps
//! its order, indentation and line endings.

mod combine;
mod edits;
mod layout;
mod number;
mod parse;
mod scalar;
mod syntax;
mod update;

#[cfg(test)]
mod tests;

use crate::byte_order_mark;
use crate::handler::{
    Combination, Combined, ContentProblem, ContentSource, FormatHandler, HandlerError, WarningKind,
};
use crate::line_ending::LineEnding;
use crate::merge::{merge_lines, MergeOutcome};
use crate::merge_type::MergeType;
use combine::{merge, Clash};
use layout::Document;
use parse::parse;

#[derive(Debug, Default)]
pub struct JsonHandler;

impl JsonHandler {
    pub fn new() -> Self {
        Self
    }

    /// `json-merge` keeps the file's value where both have a key; `json-override` takes the
    /// fragment's. Arrays take the fragment's missing entries in both (ADR-020 §3).
    fn merge_keys(&self, combination: &Combination, clash: Clash) -> Combined {
        match merged_content(combination, clash) {
            Ok(content) => Combined::changed(content),
            Err(source) => Combined::unreadable(combination, source, ContentProblem::InvalidJson),
        }
    }
}

impl FormatHandler for JsonHandler {
    fn name(&self) -> &'static str {
        "json"
    }

    /// With no merge type set, an existing JSON target is json-merged (ADR-020 §3).
    fn combine(&self, combination: &Combination) -> Result<Combined, HandlerError> {
        match combination.merge_type {
            None | Some(MergeType::JsonMerge) => {
                Ok(self.merge_keys(combination, Clash::KeepExisting))
            }
            Some(MergeType::JsonOverride) => Ok(self.merge_keys(combination, Clash::UseFragment)),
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

/// Key by key when all three are JSON values, otherwise line by line, as for TOML: an update is
/// never refused.
fn merge_keys_or_lines(base: &str, ours: &str, theirs: &str) -> MergeOutcome {
    let merged = match (parsed(base), parsed(ours), parsed(theirs)) {
        (Some(base), Some(ours), Some(theirs)) => update::merge(&base, &ours, &theirs),
        _ => None,
    };
    merged.unwrap_or_else(|| merge_lines(base, ours, theirs))
}

/// `None` for a side that is not one JSON value or has only whitespace.
fn parsed(text: &str) -> Option<Document<'_>> {
    document(text.as_bytes()).ok().flatten()
}

/// `Err` names the input that is not valid JSON: the file is then left as it is. A side with only
/// whitespace has nothing in it: an empty fragment adds nothing, an empty file takes the fragment.
fn merged_content(combination: &Combination, clash: Clash) -> Result<Vec<u8>, ContentSource> {
    let (mark, existing_bytes) = byte_order_mark::split_bytes(combination.existing);
    let (_, fragment_bytes) = byte_order_mark::split_bytes(combination.fragment);
    let existing = document(existing_bytes).map_err(|_| ContentSource::Existing)?;
    let fragment = document(fragment_bytes).map_err(|_| ContentSource::Fragment)?;
    let merged = match (existing, fragment) {
        (_, None) => return Ok(combination.existing.to_vec()),
        (Some(existing), Some(fragment)) => merge(&existing, &fragment, clash),
        (None, Some(fragment)) => {
            let line_ending = LineEnding::of_file_or_fragment(existing_bytes, fragment_bytes);
            line_ending.apply_to_str(fragment.text)
        }
    };
    Ok([mark, merged.as_bytes()].concat())
}

/// `Ok(None)` for a side with only whitespace; `Err` when it is not one valid JSON value.
fn document(bytes: &[u8]) -> Result<Option<Document<'_>>, parse::Invalid> {
    let text = std::str::from_utf8(bytes).map_err(|_| parse::Invalid)?;
    if text.trim_matches([' ', '\t', '\n', '\r']).is_empty() {
        return Ok(None);
    }
    let root = parse(text).ok_or(parse::Invalid)?;
    Ok(Some(Document { text, root }))
}
