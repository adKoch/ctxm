//! An array entry replaced on both sides of an update (ADR-020 §5, amendment 1): differently is a
//! conflict, the same way is not, and changes of one side or of different entries stay clean.

use super::JsonHandler;
use crate::handler::FormatHandler;
use crate::merge::MergeOutcome;

fn updated(base: &str, ours: &str, theirs: &str) -> MergeOutcome {
    JsonHandler::new().merge(base, ours, theirs)
}

fn clean(base: &str, ours: &str, theirs: &str) -> String {
    match updated(base, ours, theirs) {
        MergeOutcome::Clean(text) => text,
        conflicted => panic!("expected a clean merge, got {conflicted:?}"),
    }
}

/// The owner's v0.5.0 smoke test: one Stop hook, `echo mine` in the file, `echo theirs` in the
/// template. The array's member is marked, so keeping a section keeps one hook.
#[test]
fn an_entry_replaced_differently_on_both_sides_is_marked_at_its_array() {
    let hook = |command: &str| {
        format!("{{\n  \"Stop\": [\n    {{\"hooks\": [{{\"type\": \"command\", \"command\": \"{command}\"}}]}}\n  ]\n}}\n")
    };
    let (base, ours, theirs) = (
        hook("echo finished"),
        hook("echo mine"),
        hook("echo theirs"),
    );

    let MergeOutcome::Conflicted(result) = updated(&base, &ours, &theirs) else {
        panic!("expected a conflict");
    };

    let section = |side: &str| side["{\n".len()..side.len() - "}\n".len()].to_string();
    let expected = format!(
        "{{\n<<<<<<< ours\n{}||||||| original\n{}=======\n{}>>>>>>> theirs\n}}\n",
        section(&ours),
        section(&base),
        section(&theirs)
    );
    assert_eq!(result, expected);
}

#[test]
fn a_root_array_with_an_entry_replaced_differently_is_a_conflict() {
    let result = updated(
        "[\n  1,\n  2\n]\n",
        "[\n  1,\n  3\n]\n",
        "[\n  1,\n  4\n]\n",
    );

    assert!(matches!(result, MergeOutcome::Conflicted(_)), "{result:?}");
}

#[test]
fn an_entry_replaced_the_same_way_on_both_sides_is_there_once() {
    let base = "{\"allow\": [\"a\", \"old\", \"c\"]}";
    let both = "{\"allow\": [\"a\", \"new\", \"c\"]}";

    assert_eq!(clean(base, both, both), both);
}

/// The TSK-125 reviewer's case and its mirror: the union is the merge.
#[test]
fn the_same_replacement_with_more_new_entries_on_one_side_is_their_union() {
    let base = "[\"a\", \"b\"]";
    let less = "[\"a\", \"X\"]";
    let more = "[\"a\", \"X\", \"Y\"]";

    assert_eq!(clean(base, less, more), more);
    assert_eq!(clean(base, more, less), more);
}

/// Neither side's new entries are all among the other's, so which replaced what is unknown.
#[test]
fn replacements_that_only_share_some_new_entries_are_a_conflict() {
    let base = "[\"a\", \"b\"]";
    let conflicted = |ours: &str, theirs: &str| {
        matches!(updated(base, ours, theirs), MergeOutcome::Conflicted(_))
    };

    assert!(conflicted("[\"a\", \"A\", \"C\"]", "[\"a\", \"B\", \"C\"]"));
    assert!(conflicted("[\"a\", \"X\", \"Y\"]", "[\"a\", \"X\", \"Z\"]"));
    assert!(conflicted("[\"a\", \"A\"]", "[\"a\", \"B\", \"C\"]"));
}

#[test]
fn an_entry_replaced_on_one_side_takes_that_side_and_the_others_additions() {
    let base = "{\"allow\": [\"a\", \"b\"]}";
    let ours = "{\"allow\": [\"a\", \"mine\"]}";
    let theirs = "{\"allow\": [\"a\", \"b\", \"new\"]}";

    assert_eq!(
        clean(base, ours, theirs),
        "{\"allow\": [\"a\", \"mine\", \"new\"]}"
    );
    assert_eq!(
        clean(base, theirs, ours),
        "{\"allow\": [\"a\", \"new\", \"mine\"]}"
    );
}

#[test]
fn an_entry_replaced_on_one_side_and_removed_on_the_other_is_no_conflict() {
    let base = "[\"a\", \"b\", \"c\"]";

    assert_eq!(
        clean(base, "[\"a\", \"mine\", \"c\"]", "[\"a\", \"c\"]"),
        "[\"a\", \"mine\", \"c\"]"
    );
}

#[test]
fn different_entries_replaced_or_entries_added_on_each_side_stay_clean() {
    let base = "[\"a\", \"b\", \"c\"]";

    assert_eq!(
        clean(base, "[\"x\", \"b\", \"c\"]", "[\"a\", \"b\", \"z\"]"),
        "[\"x\", \"b\", \"z\"]"
    );
    assert_eq!(
        clean(
            base,
            "[\"a\", \"b\", \"c\", \"x\"]",
            "[\"y\", \"a\", \"b\", \"c\"]"
        ),
        "[\"a\", \"b\", \"c\", \"x\", \"y\"]"
    );
}

/// Taking an entry out and adding another elsewhere is no replacement in place.
#[test]
fn an_entry_removed_on_both_sides_with_additions_elsewhere_stays_clean() {
    let base = "[\"a\", \"b\", \"c\"]";

    assert_eq!(
        clean(base, "[\"a\", \"c\", \"x\"]", "[\"y\", \"a\", \"c\"]"),
        "[\"a\", \"c\", \"x\", \"y\"]"
    );
}
