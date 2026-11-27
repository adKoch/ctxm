//! A local edit and a template change in different places both survive.

use super::{applied_c1, edit, file, library_c1, library_c2, plan, text, tools_changed};
use crate::history::{load_history, read_rendered, ProjectFiles};
use crate::update::UpdateChange;

const RULES_EDITED: &str = "# Rules\n\nBe brief and kind.\n\n# Tools\n\nUse cargo.\n";
const BOTH_CHANGES: &str = "# Rules\n\nBe brief and kind.\n\n# Tools\n\nUse cargo and nix.\n";

#[test]
fn an_edit_in_one_section_and_a_template_change_in_another_both_land() {
    let mut project = applied_c1();
    edit(&mut project, "CLAUDE.md", RULES_EDITED);

    let plan = plan(&library_c2(), &project);

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(text(claude.content.as_ref()), BOTH_CHANGES);
    assert_eq!(text(claude.before.as_ref()), RULES_EDITED);
    assert_eq!(claude.change, UpdateChange::Modify);
    assert!(!claude.conflicted);
    assert_eq!(plan.conflicted_files(), 0);
}

#[test]
fn the_new_history_records_the_new_commit_and_the_new_rendered_copy() {
    let mut project = applied_c1();
    edit(&mut project, "CLAUDE.md", RULES_EDITED);
    let plan = plan(&library_c2(), &project);

    project.write_all(plan.write_plan()).unwrap();

    let history = load_history(&project).unwrap().unwrap();
    assert_eq!(&history, plan.history());
    assert_eq!(history.templates[0].pin.commit(), "c2c2");
    let claude = history.file("CLAUDE.md").unwrap();
    assert!(!claude.conflicted);
    let rendered = read_rendered(&project, claude).unwrap();
    assert_eq!(String::from_utf8(rendered).unwrap(), tools_changed());
    assert_eq!(project.text("CLAUDE.md").unwrap(), BOTH_CHANGES);
}

#[test]
fn a_file_with_nothing_new_is_left_as_the_user_has_it() {
    let mut project = applied_c1();
    edit(&mut project, "CLAUDE.md", RULES_EDITED);

    let plan = plan(&library_c1(), &project);

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.change, UpdateChange::Unchanged);
    assert_eq!(text(claude.content.as_ref()), RULES_EDITED);
    let written = plan.write_plan().changes().iter();
    assert!(written
        .map(|change| &change.path)
        .all(|path| path != "CLAUDE.md"));
}

#[test]
fn an_unedited_file_takes_the_template_change() {
    let project = applied_c1();

    let plan = plan(&library_c2(), &project);

    assert_eq!(
        text(file(&plan, "CLAUDE.md").content.as_ref()),
        tools_changed()
    );
}

#[test]
fn update_values_override_the_project_values_and_are_kept() {
    let project = applied_c1();
    let values = super::values(&[("lang", "zig")]);

    let plan = super::plan_with(&library_c1(), &project, &values).unwrap();

    let language = file(&plan, "docs/language.md");
    assert_eq!(text(language.content.as_ref()), "Written in zig.\n");
    assert_eq!(language.change, UpdateChange::Modify);
    assert_eq!(plan.history().values, values);
}
