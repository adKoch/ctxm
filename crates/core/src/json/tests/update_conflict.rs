//! A key changed differently on both sides of an update: marked per key, or by lines when no
//! whole lines show it (ADR-004, ADR-020 §5).

use super::JsonHandler;
use crate::handler::FormatHandler;
use crate::merge::MergeOutcome;
use crate::resolve::find_marker;

fn conflicted(base: &str, ours: &str, theirs: &str) -> String {
    match JsonHandler::new().merge(base, ours, theirs) {
        MergeOutcome::Conflicted(text) => text,
        clean => panic!("expected a conflict, got {clean:?}"),
    }
}

/// REQ-005 §3: both changed "model"; the rest of the file still merges.
#[test]
fn the_same_key_changed_on_both_sides_is_marked_at_that_key() {
    let base = "{\n  \"model\": \"opus\",\n  \"a\": 1\n}\n";
    let ours = "{\n  \"model\": \"haiku\",\n  \"a\": 1\n}\n";
    let theirs = "{\n  \"model\": \"sonnet\",\n  \"a\": 2\n}\n";

    let result = conflicted(base, ours, theirs);

    let expected = "{\n<<<<<<< ours\n  \"model\": \"haiku\",\n||||||| original\n  \"model\": \"opus\",\n=======\n  \"model\": \"sonnet\",\n>>>>>>> theirs\n  \"a\": 2\n}\n";
    assert_eq!(result, expected);
    assert!(find_marker(result.as_bytes()).is_some());
}

#[test]
fn a_key_removed_by_the_template_and_changed_locally_takes_the_comma_before_it_in() {
    let base = "{\n  \"a\": 1,\n  \"b\": 2\n}\n";
    let ours = "{\n  \"a\": 1,\n  \"b\": 3\n}\n";

    let result = conflicted(base, ours, "{\"a\": 1}");

    let expected = "{\n<<<<<<< ours\n  \"a\": 1,\n  \"b\": 3\n||||||| original\n  \"a\": 1,\n  \"b\": 2\n=======\n  \"a\": 1\n>>>>>>> theirs\n}\n";
    assert_eq!(result, expected);
}

#[test]
fn keeping_any_one_section_leaves_valid_json() {
    let base = "{\n  \"a\": 1,\n  \"m\": 1\n}";
    let shapes = [
        (
            base,
            "{\n  \"a\": 1,\n  \"m\": 2\n}",
            "{\n  \"a\": 1,\n  \"m\": 3\n}",
        ),
        (base, "{\n  \"a\": 1,\n  \"m\": 2\n}", "{\"a\": 1}"),
        (base, "{\n  \"m\": 2,\n  \"a\": 1\n}", "{\"a\": 1}"),
        (
            "{\"a\": 1}",
            "{\n  \"a\": 1,\n  \"m\": 2\n}",
            "{\"a\": 1, \"m\": 3}",
        ),
        ("{\"a\": 1}", "{\n  \"m\": 2\n}", "{\"m\": 3}"),
    ];
    for (base, ours, theirs) in shapes {
        let result = conflicted(base, ours, theirs);
        for section in 0..3 {
            let resolved = kept(&result, section);
            assert!(super::super::parsed(&resolved).is_some(), "{resolved}");
        }
    }
}

/// The text with only one section of each conflict: 0 ours, 1 original, 2 theirs.
fn kept(conflicted: &str, section: usize) -> String {
    let mut current = None;
    let mut resolved = String::new();
    for line in conflicted.split_inclusive('\n') {
        match line.trim_end() {
            "<<<<<<< ours" => current = Some(0),
            "||||||| original" => current = Some(1),
            "=======" => current = Some(2),
            ">>>>>>> theirs" => current = None,
            _ if current.is_none_or(|at| at == section) => resolved.push_str(line),
            _ => {}
        }
    }
    resolved
}

#[test]
fn markers_take_the_files_line_ending_and_the_sides_their_own() {
    let base = "{\r\n  \"m\": 1\r\n}\r\n";
    let ours = "{\r\n  \"m\": 2\r\n}\r\n";
    let theirs = "{\n  \"m\": [\n    3\n  ]\n}\n";

    let result = conflicted(base, ours, theirs);

    let expected = "{\r\n<<<<<<< ours\r\n  \"m\": 2\r\n||||||| original\r\n  \"m\": 1\r\n=======\r\n  \"m\": [\r\n    3\r\n  ]\r\n>>>>>>> theirs\r\n}\r\n";
    assert_eq!(result, expected);
}

#[test]
fn a_conflict_on_a_line_shared_with_other_keys_is_merged_by_lines() {
    let (base, ours, theirs) = (
        "{\"m\": 1, \"a\": 1}\n",
        "{\"m\": 2, \"a\": 1}\n",
        "{\"m\": 3, \"a\": 1}\n",
    );

    let result = conflicted(base, ours, theirs);

    assert_eq!(result, "<<<<<<< ours\n{\"m\": 2, \"a\": 1}\n||||||| original\n{\"m\": 1, \"a\": 1}\n=======\n{\"m\": 3, \"a\": 1}\n>>>>>>> theirs\n");
}

#[test]
fn a_key_removed_locally_and_changed_by_the_template_is_merged_by_lines() {
    let base = "{\n  \"a\": 1,\n  \"b\": 2\n}\n";

    let result = conflicted(
        base,
        "{\n  \"a\": 1\n}\n",
        "{\n  \"a\": 1,\n  \"b\": 3\n}\n",
    );

    assert!(find_marker(result.as_bytes()).is_some());
}

/// TSK-106 review: a section without a member whose comma sits on a later line left that comma
/// stray, so such a file merges by lines.
#[test]
fn a_conflict_whose_comma_is_on_a_later_line_is_merged_by_lines() {
    let base = "{\n  \"a\": 1,\n  \"m\": 1\n}\n";
    let shapes = [
        ("{\n  \"a\": 2\n  , \"m\": 1\n}\n", "{\"m\": 1}"),
        ("{\n  \"a\": 2\n  ,\n  \"m\": 1\n}\n", "{\"m\": 1}"),
        ("{\n  \"a\": 1\n  ,\n  \"m\": 2\n}\n", "{\"a\": 1}"),
        (
            "{\n  \"a\": 1\n  ,\n  \"m\": 2\n}\n",
            "{\"a\": 1, \"m\": 3}",
        ),
    ];
    for (ours, theirs) in shapes {
        let result = JsonHandler::new().merge(base, ours, theirs);

        assert!(matches!(result, MergeOutcome::Conflicted(_)), "{ours}");
        assert_eq!(
            result,
            crate::merge::merge_lines(base, ours, theirs),
            "{ours}"
        );
    }
}

/// TSK-115: "a" and "permissions" changed on both sides and cannot be marked (the last one's
/// block takes in the one before it). The line merge alone comes out clean and drops theirs'
/// deletion, so the whole file is a conflict, each side byte for byte.
#[test]
fn a_conflict_found_per_key_never_ends_clean_by_lines() {
    let (base, ours, theirs) = (
        include_str!("../../../../../tests/vectors/json/update-unmarkable-conflict-is-a-whole-file-conflict/base"),
        include_str!("../../../../../tests/vectors/json/update-unmarkable-conflict-is-a-whole-file-conflict/ours"),
        include_str!("../../../../../tests/vectors/json/update-unmarkable-conflict-is-a-whole-file-conflict/theirs"),
    );
    let by_lines = crate::merge::merge_lines(base, ours, theirs);
    assert!(matches!(by_lines, MergeOutcome::Clean(_)));

    let result = conflicted(base, ours, theirs);

    let sections: Vec<String> = (0..3).map(|section| kept(&result, section)).collect();
    assert_eq!(sections, [ours, base, theirs]);
}
