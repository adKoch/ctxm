//! The clash warning's line for pins other than two versions (REQ-010 g, A1.4): a commit is
//! named as a commit, and a commit from the versions port is escaped (ADR-008).

use super::two_versions_support::{names, TwoVersions};
use crate::library::{clashes, Clash, LayerPin};

/// `extra` read now and, through `coding@3.0`'s plain link, at that release's commit.
fn extra_twice(library: &TwoVersions) -> Clash {
    let found = clashes(library.library(), &names(&["extra", "godot"])).unwrap();
    found.into_iter().next().unwrap()
}

// catches: a template reached by a plain link inside a release, used by the project too, not
// warned, or its commit layer not matched as the entry's source (`find.rs` on `LayerPin::Commit`).
#[test]
fn a_template_read_now_and_at_a_releases_commit_is_warned_the_later_winning() {
    let library = TwoVersions::new();
    let commit = library.release("coding", "3.0").commit;

    let clash = extra_twice(&library);

    assert_eq!(
        (clash.used, clash.replaced),
        (LayerPin::Commit(commit), LayerPin::Now)
    );
}

// catches: a commit layer or a layer read now named in the wrong words, or not at all.
#[test]
fn the_line_names_a_commit_pin_as_a_commit_and_the_library_now_as_without_a_version() {
    let library = TwoVersions::new();
    let commit = library.release("coding", "3.0").commit;

    let line = extra_twice(&library).to_string();

    let used = format!("`extra` at commit `{commit}`");
    let expected = format!(
        "`extra` without a version and {used} both write `extra/rule.md` to `EXTRA.md`; \
         {used}, linked later, is used"
    );
    assert_eq!(line, expected);
}

// catches: a project's commit pin printed as "without a version" in its plans and status,
// against "status names such a pin as a commit, not a version" (REQ-010 A1.4).
#[test]
fn a_caller_reading_the_library_at_its_commit_has_that_commit_named_for_the_library_now() {
    let library = TwoVersions::new();
    let clash = extra_twice(&library);

    let line = clash.line_at_commit("c0de0abc").to_string();

    assert!(line.starts_with("`extra` at commit `c0de0abc` and `extra` at commit "));
    assert!(!line.contains("without a version"));
}

// catches: a commit id from the versions port printed as it came, so a store could forge a
// line in the warning.
#[test]
fn a_commit_id_with_a_control_character_is_shown_escaped() {
    let mut clash = extra_twice(&TwoVersions::new());
    clash.used = LayerPin::Commit("c0de\n\u{1b}[2J".to_string());

    let line = clash.to_string();

    assert!(line.contains("`extra` at commit `c0de\\n\\u{1b}[2J`"));
    assert!(!line.contains('\n') && !line.contains('\u{1b}'));
}
