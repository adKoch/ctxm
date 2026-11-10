//! Mixed line endings (TSK-050): each line kept from the file keeps its own ending; lines ctxm
//! writes take the style of the file's first line break.

use super::*;

fn merge(base: &str, ours: &str, theirs: &str) -> MergeOutcome {
    TomlHandler::new().merge(base, ours, theirs)
}

#[test]
fn an_lf_first_mixed_file_keeps_each_line_ending_when_a_key_is_added() {
    let combined = merged("[a]\nx = 1\r\n\n[b]\r\nz = 3\n", "[a]\r\ny = 2\r\n");
    assert_eq!(text(&combined), "[a]\nx = 1\r\ny = 2\n\n[b]\r\nz = 3\n");
}

#[test]
fn a_crlf_first_mixed_file_writes_new_lines_in_crlf() {
    let combined = merged(
        "[a]\r\nx = 1\n\r\n[b]\nz = 3\r\n",
        "[a]\ny = 2\n\n[c]\nw = 4\n",
    );
    assert_eq!(
        text(&combined),
        "[a]\r\nx = 1\ny = 2\r\n\r\n[b]\nz = 3\r\n\r\n[c]\r\nw = 4\r\n"
    );
}

#[test]
fn a_changed_value_in_a_mixed_file_takes_the_first_break_style() {
    let combined = overridden("x = 1\ny = 1\r\nz = 1\n", "y = 2\r\n");
    assert_eq!(text(&combined), "x = 1\ny = 2\nz = 1\n");
}

#[test]
fn the_final_break_toml_edit_adds_to_a_mixed_file_takes_the_first_break_style() {
    let combined = merged("x = 1\r\ny = 1\nz = 1", "y = 5\n");
    assert_eq!(text(&combined), "x = 1\r\ny = 1\nz = 1\r\n");
}

/// The block's ours line is the file's own line, so it keeps its ending, as in the line-based merge.
#[test]
fn a_conflict_in_an_lf_first_mixed_file_has_lf_markers() {
    let outcome = merge(
        "x = 0\na = 1\r\nz = 0\r\n",
        "x = 0\na = 2\r\nz = 0\r\n",
        "x = 0\na = 3\r\nz = 0\r\n",
    );
    let marked = "x = 0\n<<<<<<< ours\na = 2\r\n||||||| original\na = 1\n=======\na = 3\n>>>>>>> theirs\nz = 0\r\n";
    assert_eq!(outcome, MergeOutcome::Conflicted(marked.to_string()));
}

#[test]
fn a_clean_update_of_a_crlf_first_mixed_file_keeps_unrelated_lines() {
    let outcome = merge(
        "x = 1\r\ny = 1\nz = 1\r\n",
        "x = 2\r\ny = 1\nz = 1\r\n",
        "x = 1\r\ny = 1\nz = 3\r\n",
    );
    assert_eq!(
        outcome,
        MergeOutcome::Clean("x = 2\r\ny = 1\nz = 3\r\n".to_string())
    );
}

/// Ours has no final break: it gets the file's ending before the next marker, and stays as it is.
#[test]
fn a_whole_file_conflict_of_a_crlf_file_has_crlf_markers() {
    let outcome = merge("a = []\r\nenv = 2\r\n", "env = 2\r\n[a]", "env = 2\r\n");
    let marked = "<<<<<<< ours\r\nenv = 2\r\n[a]\r\n||||||| original\r\na = []\r\nenv = 2\r\n\
                  =======\r\nenv = 2\r\n>>>>>>> theirs\r\n";
    assert_eq!(outcome, MergeOutcome::Conflicted(marked.to_string()));
}
