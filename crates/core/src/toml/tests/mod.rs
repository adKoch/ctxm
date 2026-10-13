//! TOML handler unit tests by topic; the helpers below are shared by the topic files.

mod combine;
mod invalid_content;
mod line_endings;
mod update;

use super::TomlHandler;
use crate::handler::{
    Combination, Combined, ContentProblem, ContentSource, FormatHandler, HandlerError, WarningKind,
};
use crate::merge::MergeOutcome;
use crate::merge_type::MergeType;

const TOML_MERGE: Option<MergeType> = Some(MergeType::TomlMerge);

fn combination<'a>(
    merge_type: Option<MergeType>,
    existing: &'a str,
    fragment: &'a str,
) -> Combination<'a> {
    Combination {
        target: "config.toml",
        existing: existing.as_bytes(),
        fragment: fragment.as_bytes(),
        merge_type,
    }
}

fn combine(handler: &TomlHandler, combination: Combination) -> Result<Combined, HandlerError> {
    handler.combine(&combination)
}

fn text(combined: &Combined) -> &str {
    std::str::from_utf8(&combined.content).expect("toml result")
}

fn merged(existing: &str, fragment: &str) -> Combined {
    combine(
        &TomlHandler::new(),
        combination(TOML_MERGE, existing, fragment),
    )
    .expect("toml-merge is supported")
}

fn overridden(existing: &str, fragment: &str) -> Combined {
    combine(
        &TomlHandler::new(),
        combination(Some(MergeType::TomlOverride), existing, fragment),
    )
    .expect("toml-override is supported")
}
