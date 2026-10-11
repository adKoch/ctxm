use std::collections::BTreeMap;

use ctxm_core::MergeType;

use super::*;

fn entry_with(merge_type: Option<MergeType>, render: bool) -> FlatEntry {
    FlatEntry {
        fragment: "rust/CLAUDE.md".to_string(),
        target: "CLAUDE.md".to_string(),
        merge_type,
        render,
        source: "rust".to_string(),
    }
}

#[test]
fn an_entry_line_has_five_tab_separated_fields() {
    let line = entry(&entry_with(Some(MergeType::MarkdownMerge), true));
    assert_eq!(
        line,
        "entry\trust/CLAUDE.md\tCLAUDE.md\tmarkdown-merge\trendered\trust"
    );
}

#[test]
fn an_entry_without_merge_type_says_default() {
    let line = entry(&entry_with(None, false));
    assert!(line.ends_with("\tdefault\tplain\trust"), "{line}");
}

#[test]
fn hostile_text_cannot_add_a_field_or_a_line() {
    assert_eq!(template("a\tb\nc"), "template\ta\\tb\\nc");
}

#[test]
fn show_lists_the_template_then_entries_then_variables() {
    let result = Flattened {
        template: "rust".to_string(),
        entries: vec![entry_with(None, false)],
        variables: BTreeMap::from([("lang".to_string(), "rust".to_string())]),
    };
    let lines = flattened(&result);
    assert_eq!(lines[0], "template\trust");
    assert!(lines[1].starts_with("entry\t"));
    assert_eq!(lines[2], "variable\tlang\trust");
}
