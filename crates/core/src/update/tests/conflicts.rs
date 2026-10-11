//! A change to the same place is a conflict, never resolved silently.

use super::{applied_c1, delete, edit, file, library_c1, library_c2, plan, text};
use crate::history::{load_history, ProjectFiles};
use crate::update::UpdateChange;

const TOOLS_EDITED: &str = "# Rules\n\nBe brief.\n\n# Tools\n\nUse make.\n";

/// diff3 style: ours, the base, theirs.
const MARKED: &str = "# Rules\n\nBe brief.\n\n# Tools\n\n\
<<<<<<< ours\nUse make.\n||||||| original\nUse cargo.\n=======\nUse cargo and nix.\n>>>>>>> theirs\n";

#[test]
fn both_sides_of_one_line_are_marked_diff3_style() {
    let mut project = applied_c1();
    edit(&mut project, "CLAUDE.md", TOOLS_EDITED);

    let plan = plan(&library_c2(), &project);

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(text(claude.content.as_ref()), MARKED);
    assert!(claude.conflicted);
    assert_eq!(claude.change, UpdateChange::Modify);
    assert_eq!(plan.conflicted_files(), 1);
}

#[test]
fn the_history_records_the_file_as_conflicted() {
    let mut project = applied_c1();
    edit(&mut project, "CLAUDE.md", TOOLS_EDITED);
    let plan = plan(&library_c2(), &project);

    project.write_all(plan.write_plan()).unwrap();

    let history = load_history(&project).unwrap().unwrap();
    assert!(history.file("CLAUDE.md").unwrap().conflicted);
    assert!(!history.file("docs/language.md").unwrap().conflicted);
    let lock = project.text(".ctxm/ctxm.lock").unwrap();
    assert!(lock.contains("conflicted = true"), "{lock}");
}

#[test]
fn a_conflicted_file_stays_conflicted_through_an_update_with_nothing_new() {
    let mut project = applied_c1();
    edit(&mut project, "CLAUDE.md", TOOLS_EDITED);
    project
        .write_all(plan(&library_c2(), &project).write_plan())
        .unwrap();

    let again = plan(&library_c2(), &project);

    assert!(file(&again, "CLAUDE.md").conflicted);
    assert_eq!(text(file(&again, "CLAUDE.md").content.as_ref()), MARKED);
}

#[test]
fn a_template_change_to_a_file_the_user_deleted_is_a_conflict_and_it_stays_deleted() {
    let mut project = applied_c1();
    delete(&mut project, "CLAUDE.md");

    let plan = plan(&library_c2(), &project);

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(
        (claude.before.as_ref(), claude.content.as_ref()),
        (None, None)
    );
    assert!(claude.conflicted);
    let written = plan.write_plan().changes().iter();
    assert!(written
        .map(|change| &change.path)
        .all(|path| path != "CLAUDE.md"));
    assert!(plan.history().file("CLAUDE.md").unwrap().conflicted);
}

#[test]
fn a_file_the_user_deleted_stays_deleted_when_the_template_has_nothing_new() {
    let mut project = applied_c1();
    delete(&mut project, "CLAUDE.md");

    let plan = plan(&library_c1(), &project);

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.content, None);
    assert!(!claude.conflicted);
}

#[test]
fn binary_files_changed_on_both_sides_keep_the_users_bytes_and_are_conflicted() {
    let library = super::library_c1()
        .with_template(
            "go",
            "[[entry]]\nfragment = \"logo.bin\"\ntarget = \"logo.bin\"\n",
        )
        .with_fragment_bytes("logo.bin", b"\xff\x01");
    let mut project = super::applied(&library, Default::default());
    let ours = crate::history::FileChange::write("logo.bin", b"\xff\x02".to_vec(), false);
    let plan_ours = crate::history::WritePlan::new(vec![ours]).unwrap();
    project.write_all(&plan_ours).unwrap();
    let theirs = library.with_fragment_bytes("logo.bin", b"\xff\x03");

    let plan = plan(&theirs, &project);

    let logo = file(&plan, "logo.bin");
    assert_eq!(logo.content.as_deref(), Some(&b"\xff\x02"[..]));
    assert!(logo.conflicted);
}

#[test]
fn a_conflicted_file_the_template_then_drops_is_still_counted_as_conflicted() {
    let mut project = applied_c1();
    edit(&mut project, "CLAUDE.md", TOOLS_EDITED);
    project
        .write_all(plan(&library_c2(), &project).write_plan())
        .unwrap();
    let dropped = library_c2().with_template(
        "go",
        "[[entry]]\nfragment = \"language.md\"\ntarget = \"docs/language.md\"\nrender = true\n",
    );

    let plan = plan(&dropped, &project);

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.change, UpdateChange::Keep);
    assert!(claude.conflicted);
    assert_eq!(plan.conflicted_files(), 1);
}
