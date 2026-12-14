//! The fixed words that cross a boundary are defined once in the core and listed in the contract and
//! the web types (multi-component rule 9): the three lists must hold the same words.
//!
//! A new list: the core's enum gets its `name` inside `fixed_words!`, so it has `WORDS`
//! (`crates/core/src/words/fixed_words.rs`), and a test here compares `WORDS` with the contract's
//! enum (`Contract::words`; `property_words` for one written in place, `discriminated_words` for
//! a `oneOf`) and the web type (`words/web_types.rs`: `web_words`, `web_property_words` for a
//! property of an interface, `web_tags` for a union of objects). A list narrower than its enum
//! (a resolution's changes) is kept beside the code that makes it, with a test of that code.

mod web_types;

use std::collections::BTreeSet;

use ctxm_core::library::PresetSource;
use ctxm_core::resolve::RESOLUTION_CHANGES;
use ctxm_core::status::FileState;
use ctxm_core::update::UpdateChange;
use ctxm_core::WarningKind;

use self::web_types::{web_property_words, web_tags, web_words};
use super::oracle::contract;

/// catches: a mark word added to (or left out of) the core, the contract's `Mark` or the web `Mark`
/// type alone, so a client or the server meets a word the other side does not know.
#[test]
fn the_mark_words_are_the_same_in_the_core_the_contract_and_the_web_types() {
    let contract: BTreeSet<String> = contract().words("Mark").into_iter().collect();
    let web = web_words("project-types.ts", "Mark");
    assert_eq!(
        core_words(ctxm_core::mark_words()),
        contract,
        "the core's words and the contract's `Mark`"
    );
    assert_eq!(
        web, contract,
        "the web `Mark` type and the contract's `Mark`"
    );
}

/// catches: a pin word added to (or left out of) the core's `LayerPin`, the contract's `ClashPin`
/// kinds or the web `ClashPin` union alone, so a plan reply's clash names a pin the page does not
/// know. The union is what `pinWords` reads, and its `switch` must name every kind to type-check.
#[test]
fn the_pin_words_are_the_same_in_the_core_the_contract_and_the_web_types() {
    let contract: BTreeSet<String> = contract()
        .discriminated_words("ClashPin")
        .into_iter()
        .collect();
    let web = web_tags("clash-types.ts", "ClashPin", "kind");
    assert_eq!(
        core_words(ctxm_core::pin_words()),
        contract,
        "the core's words and the contract's `ClashPin` kinds"
    );
    assert_eq!(
        web, contract,
        "the web `ClashPin` kinds and the contract's `ClashPin` kinds"
    );
}

/// catches: a clash state word added to (or left out of) the core's `PlanClashes`, the contract's
/// `PlanClashes` or the web `PlanClashes` union alone, so the server sends a state the contract's
/// check or the page does not know.
#[test]
fn the_clash_state_words_are_the_same_in_the_core_the_contract_and_the_web_types() {
    let states: BTreeSet<String> = contract()
        .discriminated_words("PlanClashes")
        .into_iter()
        .collect();
    let web = web_tags("clash-types.ts", "PlanClashes", "state");
    assert_eq!(
        core_words(ctxm_core::clash_state_words()),
        states,
        "the core's states and the contract's `PlanClashes`"
    );
    assert_eq!(
        web, states,
        "the web `PlanClashes` states and the contract's"
    );
}

// catches: a warning word added to (or left out of) the core's `WarningKind`, the contract's
// `Warning` or the web `Warning` type alone, so a plan reply carries a warning the contract's
// check or the page does not know.
#[test]
fn the_warning_words_are_the_same_in_the_core_the_contract_and_the_web_types() {
    let contract: BTreeSet<String> = contract().words("Warning").into_iter().collect();
    let web = web_words("project-types.ts", "Warning");
    assert_eq!(
        core_words(WarningKind::WORDS.to_vec()),
        contract,
        "the core's words and the contract's `Warning`"
    );
    assert_eq!(
        web, contract,
        "the web `Warning` type and the contract's `Warning`"
    );
}

// catches: a change word added to (or left out of) the core's `UpdateChange`, the contract's
// `ReviewedFile.change` or `PreviewedFile.change`, or the web `ReviewedChange` type alone (the
// web `PreviewedFile` extends `ReviewedFile`), so a reviewed or previewed file carries a change
// the contract's check or the page does not know.
#[test]
fn the_reviewed_change_words_are_the_same_in_the_core_the_contract_and_the_web_types() {
    let reviewed = contract_property_words("ReviewedFile", "change");
    let web = web_words("project-types.ts", "ReviewedChange");
    assert_eq!(
        core_words(UpdateChange::WORDS.to_vec()),
        reviewed,
        "the core's words and the contract's `ReviewedFile.change`"
    );
    assert_eq!(
        contract_property_words("PreviewedFile", "change"),
        reviewed,
        "the contract's `PreviewedFile.change` and its `ReviewedFile.change`"
    );
    assert_eq!(
        web, reviewed,
        "the web `ReviewedChange` type and the contract's `ReviewedFile.change`"
    );
}

// catches: a file state added to (or left out of) the core's `FileState`, the contract's
// `FileState` or the web `FileState` type alone, so a status or diff reply carries a state the
// contract's check or the page has no word for.
#[test]
fn the_file_state_words_are_the_same_in_the_core_the_contract_and_the_web_types() {
    let contract: BTreeSet<String> = contract().words("FileState").into_iter().collect();
    let web = web_words("project-types.ts", "FileState");
    assert_eq!(
        core_words(FileState::WORDS.to_vec()),
        contract,
        "the core's words and the contract's `FileState`"
    );
    assert_eq!(
        web, contract,
        "the web `FileState` type and the contract's `FileState`"
    );
}

// catches: a word added to (or left out of) the changes a resolution makes in the core
// (`RESOLUTION_CHANGES`), the contract's `ResolutionReview.change` or the web `ResolutionReview`
// alone. `skip` is left out on purpose: `ChangeKind` has it for an apply, but a resolution
// writes the file or leaves it and never skips one, so the contract lists three words. The
// core's side is therefore the changes a resolution makes, each a `ChangeKind` named by its
// `name`, and not every `ChangeKind` word.
#[test]
fn the_resolution_change_words_are_the_same_in_the_core_the_contract_and_the_web_types() {
    let contract = contract_property_words("ResolutionReview", "change");
    let web = web_property_words("project-types.ts", "ResolutionReview", "change");
    let core = RESOLUTION_CHANGES.map(|change| change.name());
    assert_eq!(
        core_words(core.to_vec()),
        contract,
        "the changes a resolution makes and the contract's `ResolutionReview.change`"
    );
    assert_eq!(
        web, contract,
        "the web `ResolutionReview.change` and the contract's"
    );
}

// catches: a preset source word added to (or left out of) the core's `PresetSource`, the
// contract's `PresetSource` or the web `PresetSource` type alone, so `getTemplate` sends a
// preset source word the client does not know.
#[test]
fn the_preset_source_words_are_the_same_in_the_core_the_contract_and_the_web_types() {
    let contract: BTreeSet<String> = contract().words("PresetSource").into_iter().collect();
    let web = web_words("types.ts", "PresetSource");
    assert_eq!(
        core_words(PresetSource::WORDS.to_vec()),
        contract,
        "the core's words and the contract's `PresetSource`"
    );
    assert_eq!(
        web, contract,
        "the web `PresetSource` type and the contract's `PresetSource`"
    );
}

fn contract_property_words(schema: &str, property: &str) -> BTreeSet<String> {
    let words = contract().property_words(schema, property);
    words.into_iter().collect()
}

fn core_words(words: Vec<&str>) -> BTreeSet<String> {
    words.into_iter().map(String::from).collect()
}
