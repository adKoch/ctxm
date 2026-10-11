//! Shapes beyond the scenarios: directory fragments, skipped targets, a user's executable file.

use super::{file, plan_template, text, values};
use crate::apply::{ChangeKind, CodeRisk};
use crate::handler::WarningKind;
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{FileChange, ProjectFiles, WritePlan};
use crate::library::tests::memory_store::MemoryStore;
use crate::MergeType;

fn one_entry_library(target: &str, merge_type: Option<&str>) -> MemoryStore {
    let merge_type = merge_type.map_or(String::new(), |name| format!("merge-type = \"{name}\"\n"));
    let template = format!("[[entry]]\nfragment = \"a\"\ntarget = \"{target}\"\n{merge_type}");
    MemoryStore::default()
        .with_template("t", &template)
        .with_fragment_bytes("a", b"echo added\n")
}

fn plan_t(library: &MemoryStore, project: &MemoryProject) -> crate::apply::ApplyPlan {
    let no_values = values(&[]);
    plan_template(library, project, ("t", &no_values)).unwrap()
}

#[test]
fn a_directory_fragment_lands_file_by_file_below_its_target() {
    let template = "[[entry]]\nfragment = \"skills/review\"\ntarget = \".claude/skills/review\"\n";
    let library = MemoryStore::default()
        .with_template("t", template)
        .with_directory("skills/review")
        .with_fragment_bytes("skills/review/SKILL.md", b"# Review\n")
        .with_fragment_bytes("skills/review/bin/check", b"exit 0\n")
        .with_executable("skills/review/bin/check");

    let plan = plan_t(&library, &MemoryProject::default());

    let skill = file(&plan, ".claude/skills/review/SKILL.md");
    assert_eq!(text(&skill.content), "# Review\n");
    let check = file(&plan, ".claude/skills/review/bin/check");
    assert_eq!(check.risks, vec![CodeRisk::Executable]);
    assert_eq!(plan.history().files.len(), 2);
}

#[test]
fn an_existing_target_every_fragment_skips_is_left_alone_and_not_managed() {
    let library = one_entry_library("notes.txt", None);
    let project = MemoryProject::default().with_file("notes.txt", "mine\n");

    let plan = plan_t(&library, &project);

    let notes = file(&plan, "notes.txt");
    assert_eq!(notes.change, ChangeKind::Skip);
    assert_eq!(notes.warnings[0].kind, WarningKind::SkippedWithoutMergeType);
    assert!(plan.history().file("notes.txt").is_none());
    let paths: Vec<&str> = plan
        .write_plan()
        .changes()
        .iter()
        .map(|c| c.path.as_str())
        .collect();
    assert_eq!(paths, vec![".ctxm/ctxm.lock"]);
}

#[test]
fn a_users_executable_file_keeps_its_bit_when_a_plain_fragment_is_appended() {
    let library = one_entry_library("run.sh", Some("append"));
    let mut project = MemoryProject::default();
    let script = FileChange::write("run.sh", b"echo mine\n".to_vec(), true);
    project
        .write_all(&WritePlan::new(vec![script]).unwrap())
        .unwrap();

    let plan = plan_t(&library, &project);

    let run = file(&plan, "run.sh");
    assert_eq!(text(&run.content), "echo mine\necho added\n");
    assert!(run.executable);
    assert_eq!(
        plan.history().file("run.sh").unwrap().merge_type,
        MergeType::Append
    );
}

#[test]
fn a_new_file_without_a_merge_type_is_recorded_as_replaced() {
    let library = one_entry_library("tools/setup", None);

    let plan = plan_t(&library, &MemoryProject::default());

    let setup = plan.history().file("tools/setup").unwrap();
    assert_eq!(setup.merge_type, MergeType::Replace);
}

#[test]
fn a_binary_target_gets_the_whole_file_handler() {
    let library = one_entry_library("logo.png", Some("append"));
    let mut project = MemoryProject::default();
    let logo = FileChange::write("logo.png", vec![0x89, b'P', 0xff], false);
    project
        .write_all(&WritePlan::new(vec![logo]).unwrap())
        .unwrap();

    let refused = plan_template(&library, &project, ("t", &values(&[]))).unwrap_err();

    assert!(refused.to_string().contains("whole-file"), "{refused}");
}
