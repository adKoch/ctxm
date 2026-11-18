//! A directory fragment (a skill) is one file per file inside it: each belongs to the template
//! that has the directory, as in 0.6 (TSK-153 review).

use super::{applied, file, plan, text};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, ProjectFiles};
use crate::library::tests::memory_store::MemoryStore;
use crate::update::UpdateChange;

const SKILL: &str = r#"
[[entry]]
fragment = "skill"
target = ".claude/skills/x"
"#;

fn skill_library(text: &str) -> MemoryStore {
    MemoryStore::default()
        .with_template("go", SKILL)
        .with_directory("skill")
        .with_fragment_bytes("skill/SKILL.md", text.as_bytes())
}

#[test]
fn a_file_of_a_directory_fragment_is_updated_and_stays_the_templates() {
    let mut project = applied(&skill_library("Old.\n"), MemoryProject::default());

    let plan = plan(&skill_library("New.\n"), &project);

    let skill = file(&plan, ".claude/skills/x/SKILL.md");
    assert_eq!(skill.change, UpdateChange::Modify);
    assert_eq!(text(skill.content.as_ref()), "New.\n");
    project.write_all(plan.write_plan()).unwrap();
    let history = load_history(&project).unwrap().unwrap();
    let managed = history.file(".claude/skills/x/SKILL.md").unwrap();
    assert_eq!(managed.templates, ["go"]);
}

#[test]
fn a_new_file_in_a_directory_fragment_belongs_to_the_template() {
    let project = applied(&skill_library("Old.\n"), MemoryProject::default());
    let added = skill_library("Old.\n").with_fragment_bytes("skill/notes.md", b"Notes.\n");

    let plan = plan(&added, &project);

    assert_eq!(
        file(&plan, ".claude/skills/x/notes.md").change,
        UpdateChange::Create
    );
    let managed = plan.history().file(".claude/skills/x/notes.md").unwrap();
    assert_eq!(managed.templates, ["go"]);
}
