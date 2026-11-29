//! The fixed words that cross a boundary are defined once in the core and listed in the contract and
//! the web types (multi-component rule 9): the three lists must hold the same words.

use std::collections::BTreeSet;
use std::path::PathBuf;

use super::oracle::contract;

/// The quoted words of `export type <name> = "a" | "b";` in a web types file, however the
/// formatter wraps it.
fn web_words(file: &str, name: &str) -> BTreeSet<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../web/src/lib/api");
    let text = std::fs::read_to_string(path.join(file)).expect("the web types are readable");
    declared_words(&text, name).unwrap_or_else(|| panic!("{file} declares no {name}"))
}

/// The quoted words from a line starting `export type <name> =` to the `;` that ends it, so a
/// comment after the declaration is not read; none without the declaration.
fn declared_words(text: &str, name: &str) -> Option<BTreeSet<String>> {
    let declaration = format!("\nexport type {name} =");
    let start = text.find(&declaration)? + declaration.len();
    let body = text[start..].split(';').next()?;
    let quoted = body.split('"').skip(1).step_by(2);
    Some(quoted.map(str::to_string).collect())
}

/// catches: the web words read from the declaration's first line only, so a `Mark` the formatter
/// wraps loses its later words, or a quoted comment after it is read as a word.
#[test]
fn the_web_words_are_read_from_the_whole_declaration_however_it_wraps() {
    let text = "// types\nexport type Mark =\n  | \"a\"\n  | \"b\"; // \"c\"\nexport type Other = \"d\";\n";
    let words = declared_words(text, "Mark").expect("Mark is declared");
    assert_eq!(words, BTreeSet::from(["a".to_string(), "b".to_string()]));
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

/// catches: a pin word added to (or left out of) the core's `LayerPin`, the contract's `ClashPin` kinds
/// or the web `PinKind` type alone, so a plan reply's clash names a pin the page does not know.
#[test]
fn the_pin_words_are_the_same_in_the_core_the_contract_and_the_web_types() {
    let contract: BTreeSet<String> = contract()
        .discriminated_words("ClashPin")
        .into_iter()
        .collect();
    let web = web_words("clash-types.ts", "PinKind");
    assert_eq!(
        core_words(ctxm_core::pin_words()),
        contract,
        "the core's words and the contract's `ClashPin` kinds"
    );
    assert_eq!(
        web, contract,
        "the web `PinKind` type and the contract's `ClashPin` kinds"
    );
}

fn core_words(words: Vec<&str>) -> BTreeSet<String> {
    words.into_iter().map(String::from).collect()
}

/// catches: a clash state word added to (or left out of) the core's `PlanClashes` or the
/// contract's `PlanClashes` alone, so the server sends a state the contract's check does not know.
#[test]
fn the_clash_state_words_are_the_same_in_the_core_and_the_contract() {
    let states: BTreeSet<String> = contract()
        .discriminated_words("PlanClashes")
        .into_iter()
        .collect();
    assert_eq!(
        core_words(ctxm_core::clash_state_words()),
        states,
        "the core's states and the contract's `PlanClashes`"
    );
}
