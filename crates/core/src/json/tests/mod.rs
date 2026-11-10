//! JSON handler unit tests by topic; the helpers below are shared by the topic files.

mod combine;
mod invalid_content;
mod layout;
mod update;
mod update_conflict;
mod update_entries;
mod values;

use super::JsonHandler;
use crate::handler::{Combination, Combined, FormatHandler};
use crate::merge_type::MergeType;

const JSON_MERGE: Option<MergeType> = Some(MergeType::JsonMerge);
const JSON_OVERRIDE: Option<MergeType> = Some(MergeType::JsonOverride);
const TARGET: &str = ".claude/settings.json";

fn combined(merge_type: Option<MergeType>, existing: &str, fragment: &str) -> Combined {
    combined_bytes(merge_type, existing.as_bytes(), fragment.as_bytes())
}

fn combined_bytes(merge_type: Option<MergeType>, existing: &[u8], fragment: &[u8]) -> Combined {
    let combination = Combination {
        target: TARGET,
        existing,
        fragment,
        merge_type,
    };
    JsonHandler::new()
        .combine(&combination)
        .expect("a JSON merge type")
}

fn merged(existing: &str, fragment: &str) -> String {
    text(combined(JSON_MERGE, existing, fragment))
}

fn overridden(existing: &str, fragment: &str) -> String {
    text(combined(JSON_OVERRIDE, existing, fragment))
}

fn text(combined: Combined) -> String {
    assert!(combined.warnings.is_empty(), "{:?}", combined.warnings);
    String::from_utf8(combined.content).expect("JSON result")
}
