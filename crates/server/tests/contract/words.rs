//! The fixed words that cross a boundary are defined once in the core and listed in the contract and
//! the web types (multi-component rule 9): the three lists must hold the same words.

use std::collections::BTreeSet;
use std::path::PathBuf;

use ctxm_core::library::{LayerPin, Release, ReleaseTime, Version};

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

/// Every pin the core has, by its word. The `match` names each variant, so a pin added to the
/// core does not compile here until it joins the list.
fn core_pin_words() -> BTreeSet<String> {
    let release = Release {
        version: Version::parse("1.0").expect("a version"),
        commit: String::new(),
        released_at: ReleaseTime::from_unix_seconds(0),
    };
    let pins = [
        LayerPin::Version(release),
        LayerPin::Commit(String::new()),
        LayerPin::Now,
    ];
    let word = |pin: &LayerPin| match pin {
        LayerPin::Version(_) | LayerPin::Commit(_) | LayerPin::Now => pin.name().to_string(),
    };
    pins.iter().map(word).collect()
}

/// catches: a pin word added to (or left out of) the core's `LayerPin`, the contract's `PinKind`
/// or the web `PinKind` type alone, so a plan reply's clash names a pin the page does not know.
#[test]
fn the_pin_words_are_the_same_in_the_core_the_contract_and_the_web_types() {
    let contract: BTreeSet<String> = contract().words("PinKind").into_iter().collect();
    let web = web_words("clash-types.ts", "PinKind");
    assert_eq!(
        core_pin_words(),
        contract,
        "the core's words and the contract's `PinKind`"
    );
    assert_eq!(
        web, contract,
        "the web `PinKind` type and the contract's `PinKind`"
    );
}
