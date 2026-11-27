//! Planning a release (REQ-010 §2.2, §2.3, A1.1, l): the review since the latest version, the
//! whole template for a first release, and a link without a version released as the latest
//! version of its template, which it stays on.

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use super::release_support::{
    coding_changed_since_2_0, plan_on, release, CODING_AT_2_0, CODING_NOW,
};
use super::version_support::version;
use crate::library::{
    ReleasePlan, ReleasePlanError, ReleaseWriter, Releases, TemplateFile, TemplateReference,
};

/// Each reviewed file with the word of its change.
fn changes(plan: &ReleasePlan) -> Vec<(TemplateFile, &'static str)> {
    let review = plan.review().iter();
    review
        .map(|file| (file.file.clone(), file.change().name()))
        .collect()
}

fn fragment(path: &str) -> TemplateFile {
    TemplateFile::Fragment(path.to_string())
}

fn latest_version(library: &MemoryLibrary, template: &str) -> String {
    let name = TemplateReference::parse(template).unwrap();
    let releases = Releases::read(library, &name).unwrap();
    releases.latest().unwrap().version.to_string()
}

// catches: a review compared with the library as it is now or with an older release instead of
// the latest version; a file of a directory fragment, an executable mark, a dropped entry or the
// `template.toml` missing from it; a release stored under another version (REQ-010 acceptance
// "a template is released").
#[test]
fn a_template_changed_since_its_latest_version_is_reviewed_since_it_and_released_next() {
    let library = coding_changed_since_2_0();

    let plan = plan_on(&library, "coding", "3.0").unwrap();
    library.store_release(plan.release()).unwrap();

    assert_eq!(plan.since().unwrap().version.to_string(), "2.0");
    let expected = [
        (TemplateFile::Manifest, "modify"),
        (fragment("coding/hook.sh"), "modify"),
        (fragment("coding/new.md"), "create"),
        (fragment("coding/old.md"), "remove"),
        (fragment("coding/rule.md"), "modify"),
        (fragment("coding/skill/b.md"), "remove"),
        (fragment("coding/skill/c.md"), "create"),
    ];
    assert_eq!(changes(&plan), expected);
    let manifest = &plan.review()[0];
    assert_eq!(
        manifest.before.as_ref().unwrap().bytes,
        CODING_AT_2_0.as_bytes()
    );
    assert_eq!(latest_version(&library, "coding"), "3.0");
}

// catches: a first release reviewing nothing, or only the files that differ from some state,
// instead of the whole template.
#[test]
fn a_first_release_reviews_every_file_of_the_template() {
    let content = MemoryStore::default()
        .with_template(
            "solo",
            "[[entry]]\nfragment = \"solo/a.md\"\ntarget = \"A.md\"\n",
        )
        .with_fragment_bytes("solo/a.md", b"A.\n");
    let library = MemoryLibrary::new(content);

    let plan = plan_on(&library, "solo", "1.0").unwrap();

    assert_eq!(plan.since(), None);
    let expected = [
        (TemplateFile::Manifest, "create"),
        (fragment("solo/a.md"), "create"),
    ];
    assert_eq!(changes(&plan), expected);
}

// catches: a link without a version released as written, so the release follows the linked
// template's later versions; written as the last-listed or the highest-by-text version instead
// of the latest in the order; or the rest of the text, a comment included, rewritten.
#[test]
fn a_link_without_a_version_is_released_as_the_latest_version_in_the_order() {
    let library = coding_changed_since_2_0();

    let plan = plan_on(&library, "coding", "3.0").unwrap();

    let released = CODING_NOW.replace("link = \"base\"", "link = \"base@1.1\"");
    assert_eq!(plan.release().manifest, released);
    let content = MemoryStore::default()
        .with_template("coding", "")
        .with_template("game", "[[entry]]\nlink = 'coding'\n");
    let ordered = MemoryLibrary::new(content)
        .with_release("coding", "2.1-a", 100)
        .with_release("coding", "2.1-b", 200)
        .with_release("coding", "2.0", 300);
    let game = plan_on(&ordered, "game", "1.0").unwrap();
    assert_eq!(
        game.release().manifest,
        "[[entry]]\nlink = \"coding@2.1-b\"\n"
    );
}

// catches: a link without a version in an inline table of an `entry = [...]` array refused, or
// released as written, where the same link in an `[[entry]]` table is released at its latest
// version; or the rest of the array, a comment included, rewritten.
#[test]
fn a_link_without_a_version_in_an_inline_table_is_released_as_the_latest_version() {
    let written = "entry = [\n  { fragment = \"game/a.md\", target = \"A.md\" },\n  \
                   { link = \"coding\" }, # the rules\n]\n";
    let content = MemoryStore::default()
        .with_template("coding", "")
        .with_template("game", written)
        .with_fragment_bytes("game/a.md", b"A.\n");
    let library = MemoryLibrary::new(content).with_release("coding", "2.0", 100);

    let plan = plan_on(&library, "game", "1.0").unwrap();

    let released = written.replace("{ link = \"coding\" }", "{ link = \"coding@2.0\" }");
    assert_eq!(plan.release().manifest, released);
}

// catches: a link released as a version that moves to a later version of its template, so a
// released template changes, or reads as changed, when the template it links is released
// again (REQ-010 l, §3).
#[test]
fn a_link_released_as_a_version_stays_on_it_when_its_template_is_released_again() {
    let linking = |coding: &str| {
        MemoryStore::default()
            .with_template("coding", coding)
            .with_template("game", "[[entry]]\nlink = \"coding\"\n")
    };
    let library = MemoryLibrary::new(linking(""))
        .with_release("coding", "2.0", 100)
        .with_commit(linking("[template]\ndescription = \"Later\"\n"));

    release(&library, "game", "1.0");
    release(&library, "coding", "3.0");

    let error = plan_on(&library, "game", "1.1").unwrap_err();
    let unchanged = ReleasePlanError::NothingChanged {
        template: "game".to_string(),
        latest: version("1.0"),
    };
    assert_eq!(error, unchanged);
}
