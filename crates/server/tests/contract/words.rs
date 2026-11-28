//! The fixed words that cross a boundary are defined once in the core and listed in the contract and
//! the web types (multi-component rule 9): the three lists must hold the same words.

use std::collections::BTreeSet;
use std::path::PathBuf;

use super::oracle::contract;

/// The quoted words of `export type <name> = "a" | "b";` in a web types file.
fn web_words(file: &str, name: &str) -> BTreeSet<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../web/src/lib/api");
    let text = std::fs::read_to_string(path.join(file)).expect("the web types are readable");
    let declaration = format!("export type {name} =");
    let line = text.lines().find(|line| line.starts_with(&declaration));
    let line = line.unwrap_or_else(|| panic!("{file} declares no {name}"));
    let quoted = line.split('"').skip(1).step_by(2);
    quoted.map(str::to_string).collect()
}

/// catches: a mark word added to (or left out of) the core, the contract's `Mark` or the web `Mark`
/// type alone, so a client or the server meets a word the other side does not know.
#[test]
fn the_mark_words_are_the_same_in_the_core_the_contract_and_the_web_types() {
    let core: BTreeSet<String> = ctxm_core::mark_words()
        .into_iter()
        .map(String::from)
        .collect();
    let contract: BTreeSet<String> = contract().words("Mark").into_iter().collect();
    let web = web_words("project-types.ts", "Mark");
    assert_eq!(core, contract, "the core's words and the contract's `Mark`");
    assert_eq!(
        web, contract,
        "the web `Mark` type and the contract's `Mark`"
    );
}
