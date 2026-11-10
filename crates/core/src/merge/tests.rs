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

#[test]
fn a_clean_line_merge_of_a_conflict_found_per_key_is_a_whole_file_conflict() {
    let outcome = conflicted_by_lines("a\r\nb\r\n", "a\r\nb\r\n", "a\r\nc");
    let whole = "<<<<<<< ours\r\na\r\nb\r\n||||||| original\r\na\r\nb\r\n=======\r\na\r\nc\r\n>>>>>>> theirs\r\n";
    assert_eq!(outcome, MergeOutcome::Conflicted(whole.into()));
}

#[test]
fn a_conflicted_line_merge_of_a_conflict_found_per_key_is_kept() {
    let outcome = conflicted_by_lines("a\n", "mine\n", "theirs\n");
    assert_eq!(outcome, merge_lines("a\n", "mine\n", "theirs\n"));
}

/// The BOM matrix of an update (ADR-014): every handler, a clean and a conflicting shape each.
mod byte_order_mark {
    use crate::handler::FormatHandler;
    use crate::{MarkdownHandler, MergeOutcome, TextHandler, TomlHandler, WholeFileHandler};

    const BOM: &str = "\u{feff}";

    /// Base, ours and theirs of an update, none with a byte-order mark.
    type Update = [&'static str; 3];

    fn updates() -> Vec<(&'static dyn FormatHandler, Update)> {
        vec![
            (&TextHandler, ["a\nb\nc\n", "a\nb\nC\n", "A\nb\nc\n"]),
            (&TextHandler, ["a\n", "mine\n", "theirs\n"]),
            (&WholeFileHandler, ["a\nb\nc\n", "a\nb\nC\n", "A\nb\nc\n"]),
            (
                &MarkdownHandler,
                ["## A\nx\n", "# T\n\n## A\nx\n", "## A\ny\n"],
            ),
            (&MarkdownHandler, ["## A\nx\n", "## A\nmine\n", "## A\ny\n"]),
            (&TomlHandler, ["a = 1\n", "a = 1\nb = 2\n", "a = 3\n"]),
            (&TomlHandler, ["a = 1\n", "a = 2\n", "a = 3\n"]),
        ]
    }

    fn after_mark(mark: &str, outcome: MergeOutcome) -> MergeOutcome {
        match outcome {
            MergeOutcome::Clean(text) => MergeOutcome::Clean(format!("{mark}{text}")),
            MergeOutcome::Conflicted(text) => MergeOutcome::Conflicted(format!("{mark}{text}")),
        }
    }

    #[test]
    fn a_fragment_bom_merges_as_if_absent_and_the_file_bom_stays_first() {
        for (handler, [base, ours, theirs]) in updates() {
            for [file_mark, base_mark, theirs_mark] in marks() {
                let outcome = handler.merge(
                    &format!("{base_mark}{base}"),
                    &format!("{file_mark}{ours}"),
                    &format!("{theirs_mark}{theirs}"),
                );
                let expected = after_mark(file_mark, handler.merge(base, ours, theirs));
                let row = [file_mark, base_mark, theirs_mark].map(|mark| !mark.is_empty());
                assert_eq!(
                    outcome,
                    expected,
                    "{} {ours:?} marks {row:?}",
                    handler.name()
                );
            }
        }
    }

    /// Every combination of a mark on the file, the base and the new render.
    fn marks() -> impl Iterator<Item = [&'static str; 3]> {
        let either = ["", BOM];
        either.into_iter().flat_map(move |file| {
            either
                .into_iter()
                .flat_map(move |base| either.into_iter().map(move |theirs| [file, base, theirs]))
        })
    }
}

#[test]
fn diffy_glues_markers_to_a_side_without_final_newline() {
    let marked = diffy::merge("a\nc", "a\nb", "a\nd").unwrap_err();
    assert_eq!(
        marked,
        "a\n<<<<<<< ours\nb||||||| original\nc=======\nd>>>>>>> theirs\n"
    );
}

#[test]
fn every_marker_stands_on_its_own_line() {
    let outcome = merge_lines("a\nc", "a\nb", "a\nd");
    assert_eq!(
        outcome,
        MergeOutcome::Conflicted(
            "a\n<<<<<<< ours\nb\n||||||| original\nc\n=======\nd\n>>>>>>> theirs\n".into()
        )
    );
}

#[test]
fn shared_last_line_without_final_newline_stays_without_one() {
    let outcome = merge_lines("a\nz", "b\nz", "c\nz");
    assert_eq!(
        outcome,
        MergeOutcome::Conflicted(
            "<<<<<<< ours\nb\n||||||| original\na\n=======\nc\n>>>>>>> theirs\nz".into()
        )
    );
}

mod markers_on_own_lines;
