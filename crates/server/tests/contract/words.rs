//! The fixed words that cross a boundary are defined once in the core and listed in the contract and
//! the web types (multi-component rule 9): the three lists must hold the same words.
//!
//! A new list: the core's enum gets its `name` inside `fixed_words!`, so it has `WORDS`
//! (`crates/core/src/words/fixed_words.rs`), and a test here compares `WORDS` with the contract's
//! enum (`Contract::words`, or `discriminated_words` for a `oneOf`) and the web type (`web_words`,
//! or `web_tags` for a union of objects).

use std::collections::BTreeSet;
use std::path::PathBuf;

use ctxm_core::update::UpdateChange;
use ctxm_core::WarningKind;

use super::oracle::contract;

/// The quoted words of `export type <name> = "a" | "b";` in a web types file, however the
/// formatter wraps it.
fn web_words(file: &str, name: &str) -> BTreeSet<String> {
    declared_words(&web_types(file), name).unwrap_or_else(|| panic!("{file} declares no {name}"))
}

/// The words of `field` in a web union of object types, `export type <name> = { kind: "a"; … } | …;`:
/// the words the types the page reads tell apart, so the page knows no other.
fn web_tags(file: &str, name: &str, field: &str) -> BTreeSet<String> {
    let text = web_types(file);
    declared_tags(&text, name, field).unwrap_or_else(|| panic!("{file} declares no {name}"))
}

fn web_types(file: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../web/src/lib/api");
    std::fs::read_to_string(path.join(file)).expect("the web types are readable")
}

/// The quoted words from a line starting `export type <name> =` to the `;` that ends it, so a
/// comment after the declaration is not read; none without the declaration.
fn declared_words(text: &str, name: &str) -> Option<BTreeSet<String>> {
    let quoted = declaration(text, name)?.split('"').skip(1).step_by(2);
    Some(quoted.map(str::to_string).collect())
}

/// The quoted word after each `<field>: ` in the declaration of `name`.
fn declared_tags(text: &str, name: &str, field: &str) -> Option<BTreeSet<String>> {
    let opening = format!("{field}: \"");
    let tags = declaration(text, name)?.split(&opening).skip(1);
    let words = tags.filter_map(|rest| rest.split('"').next());
    Some(words.map(str::to_string).collect())
}

/// What follows `export type <name> =` at the start of a line, up to the `;` that ends it, a `;`
/// inside an object type's braces not counted.
fn declaration<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let declaration = format!("\nexport type {name} =");
    let body = &text[text.find(&declaration)? + declaration.len()..];
    let mut depth = 0_i32;
    let end = body.char_indices().find(|&(_, character)| {
        depth += i32::from(character == '{') - i32::from(character == '}');
        character == ';' && depth == 0
    });
    Some(&body[..end.map_or(body.len(), |(at, _)| at)])
}

/// catches: the web words read from the declaration's first line only, so a `Mark` the formatter
/// wraps loses its later words, or a quoted comment after it is read as a word.
#[test]
fn the_web_words_are_read_from_the_whole_declaration_however_it_wraps() {
    let text = "// types\nexport type Mark =\n  | \"a\"\n  | \"b\"; // \"c\"\nexport type Other = \"d\";\n";
    let words = declared_words(text, "Mark").expect("Mark is declared");
    assert_eq!(words, BTreeSet::from(["a".to_string(), "b".to_string()]));
}

/// catches: a union's tags read only up to the `;` inside its first object type, so a later
/// kind is never compared, or a quoted field other than the tag read as one.
#[test]
fn the_tags_of_a_web_union_are_read_past_the_semicolons_of_its_object_types() {
    let text = "\nexport type Pin =\n  | { kind: \"a\"; text: \"x\" }\n  | { kind: \"b\" }; // kind: \"c\"\n";
    let tags = declared_tags(text, "Pin", "kind").expect("Pin is declared");
    assert_eq!(tags, BTreeSet::from(["a".to_string(), "b".to_string()]));
}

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

// catches: a change word added to (or left out of) the core's `UpdateChange` or the web
// `ReviewedChange` type alone, so a reviewed file carries a change the page has no word for.
// The contract lists these words in place on `ReviewedFile.change` and `PreviewedFile.change`,
// which `Contract::words` (named enum schemas) cannot read: its side is not compared here.
#[test]
fn the_reviewed_change_words_are_the_same_in_the_core_and_the_web_types() {
    let web = web_words("project-types.ts", "ReviewedChange");
    assert_eq!(
        core_words(UpdateChange::WORDS.to_vec()),
        web,
        "the core's words and the web `ReviewedChange` type"
    );
}

fn core_words(words: Vec<&str>) -> BTreeSet<String> {
    words.into_iter().map(String::from).collect()
}
