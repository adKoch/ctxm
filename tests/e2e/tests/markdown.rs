//! Markdown handler: section-merge and the per-section 3-way update (TSK-003).

use ctxm_core::markdown::REPLACE_MARKER;
use ctxm_core::{FormatHandler, MarkdownHandler, Strategy};
use ctxm_e2e::{clean, combine_text, conflicted, count};

const CLAUDE_MD: &str = "---\ntitle: acme\n---\n# acme\n\nIntro.\n\n## Testing\n\n- unit\n\n```sh\n# run all\nmake test\n```\n\n### Slow\n\nNightly.\n\n## Release\n\nTag it.\n";

fn merge_sections(existing: &str, fragment: &str) -> String {
    combine_text(
        &MarkdownHandler,
        existing,
        fragment,
        Some(Strategy::SectionMerge),
    )
}

#[test]
fn fragment_lines_join_the_one_matching_section() {
    let result = merge_sections(CLAUDE_MD, "## Testing\n\n- e2e\n");
    assert_eq!(count(&result, "## Testing"), 1);
    let unit = result.find("- unit").expect("kept");
    let e2e = result.find("- e2e").expect("added");
    assert!(unit < e2e && e2e < result.find("### Slow").expect("kept"));
}

#[test]
fn replacing_a_section_changes_only_that_section() {
    let fragment = format!("## Release\n{REPLACE_MARKER}\n\nShip it.\n");
    let result = merge_sections(CLAUDE_MD, &fragment);
    assert!(result.contains("Ship it.") && !result.contains("Tag it."));
    assert!(!result.contains(REPLACE_MARKER));
    assert!(result.starts_with(&CLAUDE_MD[..CLAUDE_MD.find("## Release").expect("heading")]));
}

#[test]
fn a_new_subsection_lands_at_the_end_of_its_parent_not_the_file() {
    let result = merge_sections(CLAUDE_MD, "## Testing\n\n### Flaky\n\nRetry once.\n");
    let flaky = result.find("### Flaky").expect("added");
    assert!(result.find("Nightly.").expect("kept") < flaky);
    assert!(flaky < result.find("## Release").expect("kept"));
}

#[test]
fn a_new_top_level_section_goes_to_the_end_and_the_rest_is_byte_identical() {
    let result = merge_sections(CLAUDE_MD, "## Security\n\nNo secrets.\n");
    assert!(result.starts_with(CLAUDE_MD));
    assert!(result.ends_with("## Security\n\nNo secrets.\n"));
}

#[test]
fn hash_lines_in_code_fences_are_text_for_file_and_fragment() {
    let fragment = "## Testing\n\n```sh\n# a comment\n## not a heading\n```\n";
    let result = merge_sections(CLAUDE_MD, fragment);
    assert_eq!(count(&result, "# run all"), 1);
    assert_eq!(count(&result, "## not a heading"), 1);
    assert_eq!(count(&result, "## Testing"), 1);
}

#[test]
fn a_fence_hash_line_matching_a_fragment_heading_is_not_merged_into() {
    let existing = "# P\n\n```\n## Testing\n```\n\n## Other\n\nx\n";
    let result = merge_sections(existing, "## Testing\n\nnew\n");
    assert!(result.starts_with(existing));
    assert!(result.ends_with("## Testing\n\nnew\n"));
}

#[test]
fn crlf_file_and_crlf_fragment_stay_crlf() {
    let existing = CLAUDE_MD.replace('\n', "\r\n");
    let result = merge_sections(&existing, "## Testing\r\n\r\n- e2e\r\n");
    assert!(
        !result.replace("\r\n", "").contains('\n'),
        "bare LF in CRLF file"
    );
    assert!(result.contains("- e2e"));
}

#[test]
fn an_empty_file_and_a_front_matter_fragment_lose_nothing() {
    let fragment = "---\nname: skill\n---\n## Testing\n\nrun\n";
    let result = merge_sections("", fragment);
    assert!(result.contains("## Testing") && result.contains("run"));
}

#[test]
fn no_strategy_on_an_existing_markdown_file_merges_sections() {
    let result = combine_text(&MarkdownHandler, CLAUDE_MD, "## Security\n\nx\n", None);
    assert!(result.starts_with(CLAUDE_MD));
}

#[test]
fn update_keeps_a_local_edit_and_the_new_render_in_other_sections() {
    let base = "# P\n\n## Testing\n\nrun\n\n## Release\n\nTag it.\n";
    let ours = "# P\n\n## Testing\n\nrun\nmy own note\n\n## Release\n\nTag it.\n";
    let theirs = "# P\n\n## Testing\n\nrun\n\n## Release\n\nTag and sign it.\n";
    let merged = clean(MarkdownHandler.merge(base, ours, theirs));
    assert!(merged.contains("my own note") && merged.contains("Tag and sign it."));
}

#[test]
fn update_with_both_sides_changing_one_section_conflicts_without_choosing() {
    let base = "# P\n\n## Testing\n\nrun\n\n## Release\n\nTag it.\n";
    let ours = base.replace("run", "run fast");
    let theirs = base.replace("run", "run slow");
    let marked = conflicted(MarkdownHandler.merge(base, &ours, &theirs));
    assert!(marked.contains("run fast") && marked.contains("run slow"));
    assert!(marked.contains("Tag it."));
}

#[test]
fn update_local_edit_in_a_nested_section_survives_a_parent_render_change() {
    let base = "# P\n\nIntro.\n\n## A\n\n### A1\n\nx\n\n## B\n\ny\n";
    let ours = base.replace("x\n", "x\nlocal\n");
    let theirs = base.replace("Intro.", "Intro, updated.");
    let merged = clean(MarkdownHandler.merge(base, &ours, &theirs));
    assert!(merged.contains("local") && merged.contains("Intro, updated."));
}

#[test]
fn update_with_crlf_keeps_local_edit_and_new_render() {
    let base = "# P\r\n\r\n## A\r\n\r\na\r\n\r\n## B\r\n\r\nb\r\n";
    let ours = base.replace("\r\na\r\n", "\r\na local\r\n");
    let theirs = base.replace("\r\nb\r\n", "\r\nb new\r\n");
    let merged = clean(MarkdownHandler.merge(base, &ours, &theirs));
    assert!(merged.contains("a local") && merged.contains("b new"));
}
