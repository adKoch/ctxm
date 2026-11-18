//! TSK-159: a planned file says where each of its lines comes from (REQ-009 §2.4).

use super::{go_library, plan_go, plan_template, project_with_claude_md, values};
use crate::apply::{ApplyPlan, LineMark};
use crate::history::tests::memory_files::MemoryProject;
use crate::library::tests::memory_store::MemoryStore;

/// `both` links `a` then `b`; each adds a section to CLAUDE.md with the given merge type.
fn linked_library(b_merge_type: &str, b_section: &[u8]) -> MemoryStore {
    let entry = |fragment: &str, merge_type: &str| {
        format!("[[entry]]\nfragment = \"{fragment}\"\ntarget = \"CLAUDE.md\"\nmerge-type = \"{merge_type}\"\n")
    };
    MemoryStore::default()
        .with_template("both", "[[entry]]\nlink = \"a\"\n[[entry]]\nlink = \"b\"\n")
        .with_template("a", &entry("a.md", "markdown-merge"))
        .with_template("b", &entry("b.md", b_merge_type))
        .with_fragment_bytes("a.md", b"# A\n\nFirst rule.\nSecond rule.\n")
        .with_fragment_bytes("b.md", b_section)
}

fn plan_both(library: &MemoryStore, project: &MemoryProject) -> ApplyPlan {
    plan_template(library, project, ("both", &values(&[]))).unwrap()
}

/// Each line of `path` behind its mark: `a: line`, `existing: line`.
fn marked_lines(plan: &ApplyPlan, path: &str) -> Vec<String> {
    let content = &super::file(plan, path).content;
    let text = std::str::from_utf8(content).unwrap();
    let marks = plan.marks(path).unwrap();
    assert_eq!(text.lines().count(), marks.len(), "one mark per line");
    let names = marks.iter().map(|mark| match mark {
        LineMark::Existing => "existing",
        LineMark::Layer(source) => source,
    });
    let pairs = names.zip(text.lines());
    pairs
        .map(|(mark, line)| format!("{mark}: {line}"))
        .collect()
}

#[test]
fn sections_from_two_linked_templates_and_the_owners_are_marked_apart() {
    let library = linked_library("markdown-merge", b"# B\n\nB's rule.\n");
    let project = MemoryProject::default().with_file("CLAUDE.md", "# Mine\n\nMy notes.\n");

    let plan = plan_both(&library, &project);

    let expected = [
        "existing: # Mine",
        "existing: ",
        "existing: My notes.",
        "a: ",
        "a: # A",
        "a: ",
        "a: First rule.",
        "a: Second rule.",
        "b: ",
        "b: # B",
        "b: ",
        "b: B's rule.",
    ];
    assert_eq!(marked_lines(&plan, "CLAUDE.md"), expected);
}

#[test]
fn a_line_a_later_template_replaces_is_marked_by_it_and_the_rest_stays() {
    let replacing = b"# A\n\nFirst rule.\nB's second rule.\n";
    let library = linked_library("markdown-replace", replacing);

    let plan = plan_both(&library, &MemoryProject::default());

    let expected = ["a: # A", "a: ", "a: First rule.", "b: B's second rule."];
    assert_eq!(marked_lines(&plan, "CLAUDE.md"), expected);
}

#[test]
fn a_new_file_is_marked_by_its_template_and_the_plan_names_no_other_path() {
    let plan = plan_go(&go_library(), &MemoryProject::default()).unwrap();

    let settings = plan.marks(".claude/settings.json").unwrap();
    assert_eq!(settings, [LineMark::Layer("go".to_string())]);
    assert!(plan.marks("README.md").is_none());
}

#[test]
fn every_planned_file_has_one_mark_per_line() {
    let plan = plan_go(&go_library(), &project_with_claude_md()).unwrap();

    for file in plan.files() {
        let lines = file.content.split_inclusive(|byte| *byte == b'\n').count();
        assert_eq!(
            plan.marks(&file.path).unwrap().len(),
            lines,
            "{}",
            file.path
        );
    }
}
