use super::*;

#[test]
fn edits_on_different_lines_merge_cleanly() {
    let outcome = merge_lines("a\nb\nc\nd\ne\n", "A\nb\nc\nd\ne\n", "a\nb\nc\nd\nE\n");
    assert_eq!(outcome, MergeOutcome::Clean("A\nb\nc\nd\nE\n".into()));
}

#[test]
fn different_edits_of_one_line_are_a_conflict_with_both_sides() {
    let MergeOutcome::Conflicted(marked) = merge_lines("a\n", "mine\n", "theirs\n") else {
        panic!("expected a conflict");
    };
    assert!(marked.contains("mine\n") && marked.contains("theirs\n"));
}
