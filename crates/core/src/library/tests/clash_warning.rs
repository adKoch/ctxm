//! The clash warning (REQ-010 d, g, k): two pins of one template writing one entry, named with
//! the entry, both pins, and a newer release that would remove the clash.

use super::two_versions_support::{linking, names, TwoVersions};
use crate::library::{clashes, clashes_listed, Clash, LayerPin, Listed, Remedy, TemplateReference};

fn clashes_of(library: &TwoVersions, templates: &[&str]) -> Vec<Clash> {
    clashes(library.library(), &names(templates)).unwrap()
}

fn on_rule(used: LayerPin, replaced: LayerPin, removed_by: Option<Remedy>) -> Clash {
    Clash {
        template: "coding".to_string(),
        fragment: "coding/rule.md".to_string(),
        target: "RULE.md".to_string(),
        used,
        replaced,
        removed_by,
    }
}

fn reference(text: &str) -> TemplateReference {
    TemplateReference::parse(text).unwrap()
}

// catches: two versions writing one entry settled without a word, so the owner never learns one
// template lost the version it links (REQ-010 d).
#[test]
fn two_versions_writing_one_entry_are_warned_naming_it_and_both_versions() {
    let library = TwoVersions::new();

    let found = clashes_of(&library, &["python", "godot"]);

    let expected = on_rule(
        library.pin("coding", "3.0"),
        library.pin("coding", "2.0"),
        None,
    );
    assert_eq!(found, [expected]);
}

// catches: the remedy left out, or taken as the linker's latest release whatever it links
// (`python@1.2` links `coding@2.0` again).
#[test]
fn a_newer_release_of_the_older_versions_linker_that_links_the_newer_one_is_named() {
    let pinned = linking(&["python@1.0", "godot"]);
    let library = TwoVersions::new().with_template("game", &pinned);

    let found = clashes_of(&library, &["game"]);

    let remedy = Remedy {
        release: reference("python@1.1"),
        links: reference("coding@3.0"),
    };
    assert_eq!(found[0].removed_by, Some(remedy));
}

// catches: a linker read without a version given a "newer" release, though nothing places it in
// the version order.
#[test]
fn a_linker_read_without_a_version_has_no_remedy() {
    let library = TwoVersions::new();

    let found = clashes_of(&library, &["python", "godot"]);

    assert_eq!(found[0].removed_by, None);
}

// catches: a commit pin against a version not warned, or warned the other way round
// (REQ-010 g: the later layer in link order wins).
#[test]
fn a_version_and_the_template_read_without_one_are_warned_the_same_way() {
    let library = TwoVersions::new();

    let found = clashes_of(&library, &["coding", "python"]);

    let expected = on_rule(library.pin("coding", "2.0"), LayerPin::Now, None);
    assert_eq!(found, [expected]);
}

// catches: a clash warned for an entry a linking template overrides, which neither version gives.
#[test]
fn an_entry_a_linking_template_overrides_is_no_clash() {
    let own = "[[entry]]\nfragment = \"coding/rule.md\"\ntarget = \"RULE.md\"\n";
    let text = format!("{}{own}", linking(&["python", "godot"]));
    let library = TwoVersions::new().with_template("mine", &text);

    let found = clashes_of(&library, &["mine"]);

    assert_eq!(found, []);
}

// catches: a warning line missing the entry, a pin or the remedy.
#[test]
fn the_warning_reads_as_one_line_naming_the_entry_both_pins_and_the_remedy() {
    let pinned = linking(&["python@1.0", "godot"]);
    let library = TwoVersions::new().with_template("game", &pinned);

    let message = clashes_of(&library, &["game"])[0].to_string();

    assert_eq!(
        message,
        "`coding@2.0` and `coding@3.0` both write `coding/rule.md` to `RULE.md`; `coding@3.0`, \
         linked later, is used; `python@1.1` links `coding@3.0` only and would remove the clash"
    );
}

// catches: a project's templates all read as the library is now, so a template pinned at
// `coding@2.0` is warned as the library's present `coding` (REQ-010 §2.6).
#[test]
fn a_template_a_project_pinned_is_warned_at_its_pin_not_now() {
    let library = TwoVersions::new();
    let pinned = Listed {
        name: "coding".to_string(),
        from: library.coding_at("2.0"),
    };

    let found = clashes_listed(library.library(), &[pinned, Listed::now("godot")]).unwrap();

    let expected = on_rule(
        library.pin("coding", "3.0"),
        library.pin("coding", "2.0"),
        None,
    );
    assert_eq!(found, [expected]);
}
