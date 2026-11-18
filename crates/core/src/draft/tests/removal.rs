//! Removing a draft leaves nothing of it and nothing else changed.

use super::{game_draft, project_with, stored};
use crate::draft::{compose_draft_removal, read_draft};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{FileChange, ProjectFiles, WritePlan, DRAFT_PATH, LOCK_PATH};

const LOCK_TEXT: &str = "version = 5\n";
const BASE_COPY: &str = ".ctxm/base/CLAUDE.md";

fn removed(project: &mut MemoryProject) {
    let plan = compose_draft_removal(project).unwrap();
    project.write_all(&plan).unwrap();
}

#[test]
fn removing_a_draft_leaves_nothing_of_it_and_the_history_untouched() {
    let mut project = MemoryProject::default()
        .with_file(LOCK_PATH, LOCK_TEXT)
        .with_file(BASE_COPY, "# Before\n");
    stored(&mut project, &game_draft());
    removed(&mut project);
    assert_eq!(project.paths(), [BASE_COPY, LOCK_PATH]);
    assert_eq!(project.text(LOCK_PATH).unwrap(), LOCK_TEXT);
    assert_eq!(project.text(BASE_COPY).unwrap(), "# Before\n");
    assert_eq!(read_draft(&project).unwrap(), None);
}

#[test]
fn a_draft_that_no_longer_reads_is_removed_with_its_contents() {
    let mut project = project_with(&game_draft());
    let broken = project.text(DRAFT_PATH).unwrap().replace("0123abc", "");
    project.write_all(&rewrite(&broken)).unwrap();
    assert!(read_draft(&project).is_err());
    removed(&mut project);
    assert!(project.paths().is_empty(), "{:?}", project.paths());
}

#[test]
fn removing_when_there_is_no_draft_changes_nothing() {
    let mut project = MemoryProject::default().with_file(LOCK_PATH, LOCK_TEXT);
    removed(&mut project);
    assert_eq!(project.paths(), [LOCK_PATH]);
}

fn rewrite(text: &str) -> WritePlan {
    let change = FileChange::write(DRAFT_PATH, text.as_bytes().to_vec(), false);
    WritePlan::new(vec![change]).unwrap()
}
