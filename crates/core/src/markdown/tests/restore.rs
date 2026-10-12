//! The restore of an unapply (TSK-042, ADR-016): the template's part comes out section by
//! section and the user's edits stay, also next to it.

use super::*;

const ORIGINAL: &str = "# Project\n\nIntro.\n\n## Commands\n\n- build: make\n\n## Notes\n\nMine.\n";

fn restore(original: &str, rendered: &str, current: &str) -> MergeOutcome {
    MarkdownHandler.restore(rendered, current, original)
}

/// The original after the template's part went in and `edit` changed the result.
fn restored_after(fragment: &str, edit: impl Fn(&str) -> String) -> MergeOutcome {
    let rendered = markdown_merge(ORIGINAL, fragment);
    restore(ORIGINAL, &rendered, &edit(&rendered))
}

fn clean(text: &str) -> MergeOutcome {
    MergeOutcome::Clean(text.to_string())
}

#[test]
fn an_edit_on_the_line_before_an_appended_section_stays() {
    let outcome = restored_after("# Rules\n\nBe brief.\n", |text| {
        text.replace("Mine.", "Ours.")
    });
    assert_eq!(outcome, clean(&ORIGINAL.replace("Mine.", "Ours.")));
}

#[test]
fn lines_merged_into_a_section_come_out_next_to_the_users_edit() {
    let outcome = restored_after("## Commands\n\n- test: make test\n", |text| {
        text.replace("make\n", "make all\n")
            .replace("Intro.", "Hi.")
    });
    let expected = ORIGINAL
        .replace("make\n", "make all\n")
        .replace("Intro.", "Hi.");
    assert_eq!(outcome, clean(&expected));
}

#[test]
fn an_edit_of_the_templates_own_lines_conflicts() {
    let outcome = restored_after("## Commands\n\n- test: make test\n", |text| {
        text.replace("make test", "cargo test")
    });
    assert!(matches!(outcome, MergeOutcome::Conflicted(_)));
}

#[test]
fn an_edit_inside_an_appended_section_conflicts() {
    let outcome = restored_after("# Rules\n\nBe brief.\n", |text| {
        text.replace("brief", "kind")
    });
    assert!(matches!(outcome, MergeOutcome::Conflicted(_)));
}

#[test]
fn a_section_the_user_added_after_the_templates_stays_with_its_spacing() {
    let outcome = restored_after("# Rules\n\nBe brief.\n", |text| {
        format!("{text}\n# Mine\n\nKept.\n")
    });
    let expected = format!("{ORIGINAL}\n# Mine\n\nKept.\n");
    assert_eq!(outcome, clean(&expected));
}

#[test]
fn a_paragraph_the_user_added_at_the_end_of_a_section_keeps_its_spacing() {
    let outcome = restored_after("# Rules\n\nBe brief.\n", |text| {
        text.replace("Mine.\n", "Mine.\n\nMore.\n")
    });
    assert_eq!(
        outcome,
        clean(&ORIGINAL.replace("Mine.\n", "Mine.\n\nMore.\n"))
    );
}

#[test]
fn subsections_a_replace_took_out_come_back() {
    let original = "# A\n\nx\n\n## A1\n\ny\n\n# B\n\nb\n";
    let rendered = markdown_replace(original, "# A\n\nz\n");
    let current = rendered.replace("\nb\n", "\nB!\n");
    let outcome = restore(original, &rendered, &current);
    assert_eq!(outcome, clean(&original.replace("\nb\n", "\nB!\n")));
}

#[test]
fn a_section_the_template_changed_and_the_user_deleted_conflicts() {
    let rendered = markdown_merge(ORIGINAL, "## Commands\n\n- test: make test\n");
    let start = rendered.find("## Commands").unwrap();
    let end = rendered.find("## Notes").unwrap();
    let current = format!("{}{}", &rendered[..start], &rendered[end..]);
    assert!(matches!(
        restore(ORIGINAL, &rendered, &current),
        MergeOutcome::Conflicted(_)
    ));
}

#[test]
fn moved_sections_merge_as_one_text() {
    let original = "# A\na\n# B\nb\n";
    let rendered = "# A\na\n# B\nb\nadded\n";
    let current = "# B\nb\nadded\n# A\nA!\n";
    let outcome = restore(original, rendered, current);
    assert_eq!(outcome, clean("# B\nb\n# A\nA!\n"));
}

#[test]
fn crlf_a_mark_and_no_final_break_come_back() {
    let original = "\u{feff}# A\r\n\r\nx\r\n\r\n## B\r\n\r\ny";
    let rendered = markdown_merge(original, "# A\n\nadded\n\n# T\n\nt\n");
    let current = rendered.replace("x\r\n", "X\r\n");
    let outcome = restore(original, &rendered, &current);
    assert_eq!(outcome, clean(&original.replace("x\r\n", "X\r\n")));
}

#[test]
fn a_mark_the_user_removed_stays_removed() {
    let original = "\u{feff}# A\n\nx\n";
    let rendered = markdown_merge(original, "# T\n\nt\n");
    let current = rendered
        .trim_start_matches('\u{feff}')
        .replace("x\n", "X\n");
    let outcome = restore(original, &rendered, &current);
    assert_eq!(outcome, clean("# A\n\nX\n"));
}

#[test]
fn renaming_the_users_own_heading_still_takes_the_templates_section_out() {
    let original = "---\ntitle: x\n---\n# Project\n\n## Notes\n\nMine.\n";
    let rendered = markdown_merge(original, "## Commands\n\n- make test\n");
    let current = rendered.replace("# Project", "# My project");
    let outcome = restore(original, &rendered, &current);
    assert_eq!(
        outcome,
        clean(&original.replace("# Project", "# My project"))
    );
}

#[test]
fn an_edit_of_the_templates_heading_conflicts() {
    for edited in ["# Rules!\n", "## Rules\n", ""] {
        let outcome = restored_after("# Rules\n\nBe brief.\n", |text| {
            text.replace("# Rules\n", edited)
        });
        assert!(matches!(outcome, MergeOutcome::Conflicted(_)), "{edited:?}");
    }
}
