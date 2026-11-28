//! Flattening and the lineage follow a link with a version as the library was at that release
//! (REQ-010 A1.1, §3), on a library where `coding` changed since its 2.0 release.

use super::changed_since_release::ChangedSinceRelease;
use super::memory_store::MemoryStore;
use super::version_support::version;
use crate::library::{
    flatten, lineage, Ancestor, AncestorKind, EntryProblem, FlatEntry, Library, LibraryError,
    Manifest, PathProblem, ReadFrom, TemplateReference,
};

fn targets(entries: &[FlatEntry]) -> Vec<&str> {
    entries.iter().map(|entry| entry.target.as_str()).collect()
}

fn entry_for<'a>(entries: &'a [FlatEntry], target: &str) -> &'a FlatEntry {
    let found = entries.iter().find(|entry| entry.target == target);
    found.unwrap_or_else(|| panic!("no entry for {target}"))
}

pub(super) fn lineage_of(library: Library<'_>, template: &str) -> crate::library::Lineage {
    let text = library.store.read_template(template).unwrap().unwrap();
    lineage(
        library,
        template,
        &Manifest::parse(template, &text).unwrap(),
    )
    .unwrap()
}

fn ancestor(template: &str, kind: AncestorKind) -> Ancestor {
    Ancestor {
        template: template.to_string(),
        kind,
        in_library: true,
    }
}

// catches: a link's version ignored, so a template follows the library as it is now instead of
// the release it names (REQ-010 §3).
#[test]
fn a_link_with_a_version_flattens_its_template_as_at_that_release() {
    let library = ChangedSinceRelease::new();

    let flattened = flatten(library.library(), "game").unwrap();

    assert_eq!(
        targets(&flattened.entries),
        ["RULE.md", "hooks/check.sh", "skills/coding", "BASE.md"]
    );
    assert_eq!(
        entry_for(&flattened.entries, "RULE.md").read_from,
        library.at_release()
    );
}

// catches: a plain link inside a released template read as the library is now, so the release
// changes when the template it links is edited.
#[test]
fn a_plain_link_inside_a_released_template_is_read_at_that_release() {
    let library = ChangedSinceRelease::new();

    let flattened = flatten(library.library(), "game").unwrap();

    assert_eq!(entry_for(&flattened.entries, "BASE.md").source, "base");
    assert_eq!(
        entry_for(&flattened.entries, "BASE.md").read_from,
        library.at_release()
    );
}

// catches: a link without a version read at a release (the latest, say) once releases exist.
#[test]
fn a_link_without_a_version_reads_the_library_as_it_is_now() {
    let library = ChangedSinceRelease::new();

    let flattened = flatten(library.library(), "plain").unwrap();

    let without_releases = flatten(Library::of(&library.now), "plain").unwrap();
    assert_eq!(flattened, without_releases);
    assert!(targets(&flattened.entries).contains(&"NEW.md"));
    assert!(flattened
        .entries
        .iter()
        .all(|entry| entry.read_from == ReadFrom::Now));
}

// catches: a version the template was never released at read silently from the library as it
// is now (the versions port gives `None` for it).
#[test]
fn a_link_to_a_version_its_template_has_no_release_of_is_refused_naming_it() {
    let library = ChangedSinceRelease::new();

    let refused = flatten(library.library(), "ahead").unwrap_err();

    let expected = LibraryError::UnknownVersion {
        reference: TemplateReference::parse("coding@9.9").unwrap(),
        linked_from: Some("ahead".to_string()),
    };
    assert_eq!(refused, expected);
    assert!(refused.to_string().contains("`coding@9.9`"), "{refused}");
    assert_eq!(
        lineage_of(library.library(), "ahead").problem,
        Some(expected)
    );
}

// catches: a lineage that lists `coding@2.0` as a missing template, or walks coding's links as
// they are now rather than as flattening reads them.
#[test]
fn the_lineage_follows_a_link_with_a_version_as_flattening_does() {
    let library = ChangedSinceRelease::new();

    let found = lineage_of(library.library(), "game");

    let via_coding = AncestorKind::Indirect {
        via: "coding".to_string(),
    };
    assert_eq!(
        found.ancestors,
        [
            ancestor("coding", AncestorKind::Direct),
            ancestor("base", via_coding)
        ]
    );
    assert_eq!(found.problem, None);
}

// catches: the link check run on the whole text, so a name the store must never see (`a/`)
// reaches it because `a/@2.0` as a whole is canonical.
#[test]
fn a_link_whose_name_before_the_version_is_unsafe_is_refused() {
    let text = "[[entry]]\nlink = \"a/@2.0\"\n";
    let store = MemoryStore::default().with_template("t", text);

    let refused = flatten(Library::of(&store), "t").unwrap_err();

    let expected = LibraryError::InvalidEntry {
        template: "t".to_string(),
        entry: "entry 1 (link `a/@2.0`)".to_string(),
        problem: EntryProblem::UnsafeLinkName {
            name: "a/".to_string(),
            version: version("2.0"),
            problem: PathProblem::NotCanonical,
        },
    };
    assert_eq!(refused, expected);
    assert!(refused.to_string().contains("`2.0`"), "{refused}");
    assert_eq!(lineage_of(Library::of(&store), "t").problem, Some(expected));
}
