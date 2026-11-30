//! A template flattened at a version the caller names (`flatten_at`), as `ctxm show
//! <template>@<version>` and the API show it (REQ-010 D8, §3).

use super::changed_since_release::ChangedSinceRelease;
use crate::library::{flatten, flatten_at, LibraryError, ReadFrom, TemplateReference};

fn reference(text: &str) -> TemplateReference {
    TemplateReference::parse(text).unwrap()
}

// catches: a version shown as the library is now, so `show coding@2.0` shows unreleased work.
#[test]
fn a_template_at_a_version_is_flattened_as_at_that_release() {
    let library = ChangedSinceRelease::new();

    let flattened = flatten_at(library.library(), &reference("coding@2.0")).unwrap();

    assert_eq!(flattened.flattened.template, "coding@2.0");
    let targets: Vec<_> = flattened
        .flattened
        .entries
        .iter()
        .map(|entry| &entry.target)
        .collect();
    assert_eq!(
        targets,
        ["RULE.md", "hooks/check.sh", "skills/coding", "BASE.md"]
    );
    let at_release = library.at_release();
    assert!(flattened
        .flattened
        .entries
        .iter()
        .all(|entry| entry.read_from == at_release));
}

// catches: a reference without a version read at the latest release instead of as the library
// is now.
#[test]
fn a_template_without_a_version_is_flattened_as_flatten_does() {
    let library = ChangedSinceRelease::new();

    let flattened = flatten_at(library.library(), &reference("coding")).unwrap();

    assert_eq!(
        flattened.flattened,
        flatten(library.library(), "coding").unwrap()
    );
    assert_eq!(flattened.release, None);
}

// catches: a caller shown another release than the one the entries were read at (the commit
// beside a preview), or none, so it lists the releases again and may name a tag moved since.
#[test]
fn a_template_at_a_version_comes_with_the_release_it_was_read_at() {
    let library = ChangedSinceRelease::new();

    let flattened = flatten_at(library.library(), &reference("coding@2.0")).unwrap();

    let ReadFrom::Release { release, .. } = library.at_release() else {
        panic!("`coding@2.0` is read at a release");
    };
    assert_eq!(flattened.release, Some(release));
}

// catches: a version the template has no release of shown as the library is now, or refused as
// if a template linked it.
#[test]
fn a_version_with_no_release_is_refused_naming_it() {
    let library = ChangedSinceRelease::new();

    let refused = flatten_at(library.library(), &reference("coding@9.9")).unwrap_err();

    let expected = LibraryError::UnknownVersion {
        reference: reference("coding@9.9"),
        linked_from: None,
    };
    assert_eq!(refused, expected);
    assert_eq!(
        refused.to_string(),
        "`coding@9.9` is no release of `coding`; name a version it has"
    );
}
