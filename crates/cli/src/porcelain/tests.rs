use std::collections::BTreeMap;

use ctxm_core::history::{ManagedFile, TemplatePin};
use ctxm_core::library::ReadFrom;
use ctxm_core::status::FileState;
use ctxm_core::MergeType;

use super::*;

fn entry_with(merge_type: Option<MergeType>, render: bool) -> FlatEntry {
    FlatEntry {
        fragment: "rust/CLAUDE.md".to_string(),
        target: "CLAUDE.md".to_string(),
        merge_type,
        render,
        target_format: ctxm_core::library::TemplateFormat::V1,
        source: "rust".to_string(),
        read_from: ReadFrom::Now,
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

#[test]
fn a_serving_record_has_the_address_the_port_and_the_token() {
    let address = "http://127.0.0.1:7400/#token=ab12";
    assert_eq!(
        serving(address, 7400, "ab12"),
        "serving\thttp://127.0.0.1:7400/#token=ab12\t7400\tab12"
    );
}

#[test]
fn a_resolved_record_escapes_the_path_and_counts_what_is_left() {
    assert_eq!(resolved("a\tb.md", 2), "resolved\ta\\tb.md\t2");
}

fn rust() -> AppliedTemplate {
    AppliedTemplate {
        name: "rust".to_string(),
        source: "local".to_string(),
        pin: TemplatePin::Commit("b2".to_string()),
    }
}

#[test]
fn an_up_to_date_record_names_the_template_with_its_pin() {
    assert_eq!(up_to_date(&rust()), "up-to-date\trust\tlocal\tb2");
}

#[test]
fn a_conflict_record_escapes_the_path() {
    assert_eq!(conflict("b\t.md"), "conflict\tb\\t.md");
}

#[test]
fn an_unapplied_record_says_what_is_left_of_the_template() {
    let gone = TemplateLeft {
        files: 0,
        applied: false,
    };
    let still = TemplateLeft {
        files: 2,
        applied: true,
    };
    assert_eq!(
        unapplied(&rust(), &gone),
        "unapplied\trust\tlocal\tb2\t0\tremoved"
    );
    assert_eq!(
        unapplied(&rust(), &still),
        "unapplied\trust\tlocal\tb2\t2\tapplied"
    );
}

#[test]
fn update_all_records_escape_the_project_path() {
    assert_eq!(project("/p\n1"), "project\t/p\\n1");
    assert_eq!(uncommitted("/p"), "working-tree\t/p\tuncommitted");
    assert_eq!(outcome("/p", "not-done"), "outcome\t/p\tnot-done");
}

fn modified_file_of(templates: &[&str]) -> FileStatus {
    let file = ManagedFile {
        path: "CLAUDE.md".to_string(),
        templates: templates.iter().map(ToString::to_string).collect(),
        merge_type: MergeType::MarkdownMerge,
        executable: false,
        has_base: true,
        base_executable: None,
        conflicted: false,
    };
    FileStatus {
        file,
        state: FileState::Modified,
    }
}

#[test]
fn a_file_record_of_one_template_keeps_its_three_fields() {
    assert_eq!(
        managed_file(&modified_file_of(&["rust"])),
        "file\tCLAUDE.md\tmodified\trust"
    );
}

#[test]
fn a_file_record_lists_its_other_templates_in_trailing_fields() {
    assert_eq!(
        managed_file(&modified_file_of(&["game-code", "nix"])),
        "file\tCLAUDE.md\tmodified\tgame-code\tnix"
    );
}

#[test]
fn a_draft_value_is_a_record_with_hostile_text_escaped() {
    let mut draft = ctxm_core::draft::Draft::default();
    draft
        .values
        .insert("wiki_path".to_string(), "a\tb\nc".to_string());
    assert_eq!(draft_setup(&draft), ["draft-value\twiki_path\ta\\tb\\nc"]);
}
