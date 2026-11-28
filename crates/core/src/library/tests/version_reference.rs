//! `<name>` and `<name>@<version>`: links, arguments and tag names (REQ-010 A1.1, decided i).

use super::version_support::version;
use crate::library::{Item, LibraryError, Manifest, PathProblem, TemplateReference};

fn read(text: &str) -> TemplateReference {
    TemplateReference::parse(text).unwrap_or_else(|error| panic!("{error}"))
}

/// The name and the version, printed, that `text` reads as.
fn parts(text: &str) -> (String, Option<String>) {
    let reference = read(text);
    let version = reference.version().map(ToString::to_string);
    (reference.name().to_string(), version)
}

fn named(name: &str) -> (String, Option<String>) {
    (name.to_string(), None)
}

fn at(name: &str, version: &str) -> (String, Option<String>) {
    (name.to_string(), Some(version.to_string()))
}

fn only_link(template_toml: &str) -> TemplateReference {
    let manifest = Manifest::parse("linking", template_toml).unwrap();
    match manifest.items.as_slice() {
        [Item::Link(link)] => read(link),
        items => panic!("one link expected, found {items:?}"),
    }
}

// catches: a link's version read as part of the template's name, or dropped, so a template
// follows another version than the one it was released with.
#[test]
fn a_link_with_a_version_names_the_template_at_that_version() {
    let link = only_link("[[entry]]\nlink = \"coding@2.1-a\"\n");

    assert_eq!(link.name(), "coding");
    assert_eq!(link.version(), Some(&version("2.1-a")));
}

// catches: a link without a version refused, or given a version, once links may name one.
#[test]
fn a_link_with_no_version_names_the_template_alone() {
    let link = only_link("[[entry]]\nlink = \"group/claude-base\"\n");

    assert_eq!(link.name(), "group/claude-base");
    assert_eq!(link.version(), None);
}

// catches: a split at the first `@`, which reads `team@2.0@1.1` as `team` at a refused version.
#[test]
fn only_the_last_at_sign_separates_the_version() {
    assert_eq!(parts("team@2.0@1.1"), at("team@2.0", "1.1"));
    assert_eq!(parts("a@b@c@3.0.1-x"), at("a@b@c", "3.0.1-x"));
    assert_eq!(parts("group/inner@1.0"), at("group/inner", "1.0"));
    assert_eq!(parts("team@2.0"), at("team", "2.0"));
}

// catches: a name check that refuses `@`, which a template's name may hold.
#[test]
fn a_name_may_hold_an_at_sign() {
    assert_eq!(parts("team@core"), named("team@core"));
    assert_eq!(parts("team@"), named("team@"));
    assert_eq!(parts("@team"), named("@team"));
}

// catches: a mistyped version repaired or half read, so `coding@2.0-` applies coding at 2.0.
#[test]
fn a_last_part_that_is_not_a_version_stays_in_the_name() {
    for text in [
        "coding@2.0-",
        "coding@2",
        "coding@2.0@x",
        "coding@2.01",
        "coding@v2.0",
    ] {
        assert_eq!(parts(text), named(text));
    }
}

// catches: a name that leaves the library accepted because a version follows it, or `..`
// hidden behind the `@`.
#[test]
fn a_reference_with_an_unsafe_name_is_refused_with_or_without_a_version() {
    for text in [
        "",
        "@2.0",
        "../x@2.0",
        "a/../b@2.0",
        "/etc/x@1.0",
        "a\\b@1.0",
        "co\nding@1.0",
        "coding@2.0/../x",
        "coding@..",
        "coding@.",
        "coding @1.0",
    ] {
        let refusal = TemplateReference::parse(text).unwrap_err();
        assert!(
            matches!(refusal, LibraryError::InvalidName { .. }),
            "{text:?}"
        );
    }
}

// catches: a tag or released link written in a form that does not read back as the same
// template and version, so a release cannot be found again.
#[test]
fn a_template_at_a_version_prints_what_reads_back_as_itself() {
    let written = [
        ("coding", "2.1-a", "coding@2.1-a"),
        ("team@2.0", "1.1", "team@2.0@1.1"),
        ("group/inner", "3.0.1", "group/inner@3.0.1"),
    ];
    for (name, released, text) in written {
        let built = TemplateReference::at(name, version(released)).unwrap();

        assert_eq!(built.to_string(), text);
        assert_eq!(read(text), built);
    }
    assert!(TemplateReference::at("../x", version("1.0")).is_err());
}

// catches: a refusal that names `a/@2.0`, which has no empty segment, for a problem only its
// name `a/` has.
#[test]
fn a_refused_reference_names_the_name_without_the_version() {
    let refusal = TemplateReference::parse("a/@2.0").unwrap_err();

    let expected = LibraryError::InvalidName {
        name: "a/".to_string(),
        version: Some(version("2.0")),
        problem: PathProblem::NotCanonical,
    };
    assert_eq!(refusal, expected);
}

// catches: a refusal of `a/@2.0` that does not say `2.0` was read as the version, so the owner
// looks for the problem in the whole text (3A note 4).
#[test]
fn a_refused_reference_says_what_was_read_as_its_version() {
    let message = TemplateReference::parse("a/@2.0").unwrap_err().to_string();

    assert!(
        message.contains("(`2.0`, after the last `@`, is read as the version)"),
        "{message}"
    );
}

// catches: a refused name that floods the terminal through its message, as a refused version
// cannot.
#[test]
fn a_refused_name_is_shown_cut() {
    let flooding = format!("{}/@2.0", "a".repeat(100_000));

    let message = TemplateReference::parse(&flooding).unwrap_err().to_string();

    assert!(message.len() < 400, "{}", message.len());
    assert!(message.contains("..."), "{message}");
}
