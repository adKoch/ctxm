use super::*;

fn merge(base: &str, ours: &str, theirs: &str) -> MergeOutcome {
    TomlHandler::new().merge(base, ours, theirs)
}

#[test]
fn a_merge_of_invalid_toml_falls_back_to_lines() {
    let outcome = merge("[a\n", "[a\nx = 1\n", "[a\n");
    assert_eq!(outcome, MergeOutcome::Clean("[a\nx = 1\n".to_string()));
}

#[test]
fn a_key_removed_by_the_new_render_is_removed_when_the_file_did_not_change_it() {
    let outcome = merge("a = 1\nb = 2\n", "a = 1\nb = 2\n", "a = 1\n");
    assert_eq!(outcome, MergeOutcome::Clean("a = 1\n".to_string()));
}

#[test]
fn an_update_of_a_file_with_windows_line_endings_keeps_them() {
    let outcome = merge(
        "x = 1\r\ny = 1\r\n",
        "x = 2\r\ny = 1\r\n",
        "x = 1\r\ny = 3\r\n",
    );
    assert_eq!(
        outcome,
        MergeOutcome::Clean("x = 2\r\ny = 3\r\n".to_string())
    );
}

#[test]
fn a_conflict_in_a_dotted_key_names_the_whole_key() {
    let outcome = merge("a.b = 1\n", "a.b = 2\n", "a.b = 3\n");
    let marked =
        "<<<<<<< ours\na.b = 2\n||||||| original\na.b = 1\n=======\na.b = 3\n>>>>>>> theirs\n";
    assert_eq!(outcome, MergeOutcome::Conflicted(marked.to_string()));
}

#[test]
fn a_line_that_looks_like_the_conflict_placeholder_is_left_alone() {
    let ours = "n = \"ctxm-conflict-0\"\nx = 2\n";
    let outcome = merge(
        "n = \"ctxm-conflict-0\"\nx = 1\n",
        ours,
        "n = \"ctxm-conflict-0\"\nx = 3\n",
    );
    let MergeOutcome::Conflicted(marked) = outcome else {
        panic!("expected a conflict");
    };
    assert!(marked.starts_with("n = \"ctxm-conflict-0\"\n<<<<<<< ours\nx = 2\n"));
}

#[test]
fn a_conflict_that_is_not_a_plain_value_is_marked_by_lines() {
    let outcome = merge("[x]\nk = 1\n", "[x]\nk = 2\n", "x = 5\n");
    assert!(matches!(outcome, MergeOutcome::Conflicted(_)));
}

#[test]
fn a_conflict_found_per_key_never_ends_clean_by_lines() {
    let (base, ours, theirs) = ("a = []\nenv = 2\n", "env = 2\n[a]\n", "env = 2\n");
    let by_lines = crate::merge::merge_lines(base, ours, theirs);
    assert_eq!(by_lines, MergeOutcome::Clean(ours.to_string()));
    let whole_file = "<<<<<<< ours\nenv = 2\n[a]\n||||||| original\na = []\nenv = 2\n=======\n\
                      env = 2\n>>>>>>> theirs\n";
    assert_eq!(
        merge(base, ours, theirs),
        MergeOutcome::Conflicted(whole_file.to_string())
    );
}
