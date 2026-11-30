//! The words the web types declare, read from `web/src/lib/api/` as text: a type of words, the tag of
//! a union of object types, or a property of an interface.

use std::collections::BTreeSet;
use std::path::PathBuf;

/// The quoted words of `export type <name> = "a" | "b";` in a web types file, however the
/// formatter wraps it.
pub fn web_words(file: &str, name: &str) -> BTreeSet<String> {
    declared_words(&web_types(file), name).unwrap_or_else(|| panic!("{file} declares no {name}"))
}

/// The words of `field` in a web union of object types, `export type <name> = { kind: "a"; … } | …;`:
/// the words the types the page reads tell apart, so the page knows no other.
pub fn web_tags(file: &str, name: &str, field: &str) -> BTreeSet<String> {
    let text = web_types(file);
    declared_tags(&text, name, field).unwrap_or_else(|| panic!("{file} declares no {name}"))
}

/// The quoted words of `<property>: "a" | "b";` in `export interface <name> { … }`: words an
/// interface lists in place, without a type of their own.
pub fn web_property_words(file: &str, name: &str, property: &str) -> BTreeSet<String> {
    let text = web_types(file);
    let words = declared_property_words(&text, name, property);
    words.unwrap_or_else(|| panic!("{file} declares no {name}.{property}"))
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

/// The quoted words of the first-level `property` of the interface `name`, up to the `;` that
/// ends the property; none without the interface or the property.
fn declared_property_words(text: &str, name: &str, property: &str) -> Option<BTreeSet<String>> {
    let opening = format!("\nexport interface {name} ");
    let body = &text[text.find(&opening)? + opening.len()..];
    let body = &body[..body.find("\n}")?];
    let field = format!("\n  {property}: ");
    let union = &body[body.find(&field)? + field.len()..];
    let quoted = union[..union.find(';')?].split('"').skip(1).step_by(2);
    Some(quoted.map(str::to_string).collect())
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

// catches: a property's words read from another interface with a field of the same name (one
// declared before it, or after its end), or read on past the `;` that ends the property.
#[test]
fn the_words_of_a_property_are_read_from_its_own_interface_up_to_its_semicolon() {
    let text = "\nexport interface Other {\n  change: \"x\";\n}\n\nexport interface Review extends Other {\n  change: \"a\" | \"b\";\n  next: \"c\";\n}\n\nexport interface Later {\n  later: \"y\";\n}\n";
    let words = declared_property_words(text, "Review", "change").expect("Review has change");
    assert_eq!(words, BTreeSet::from(["a".to_string(), "b".to_string()]));
    assert_eq!(declared_property_words(text, "Review", "later"), None);
}
