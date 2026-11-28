//! TSK-160: the marks of a file merged three ways with the file on disk follow the merged lines.

use super::preview_library::{applied, layer, mark_of, preview_at, previewed, C2};
use crate::apply::LineMark;
use crate::draft::start_draft;
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{FileChange, ProjectFiles, TemplatePin, WritePlan};

/// game-code applied at C1, then its section's line edited by the owner, which the library
/// changes too at C2.
fn edited_where_the_library_changed() -> MemoryProject {
    let mut project = MemoryProject::default();
    applied(&mut project, "game-code");
    let edited = project
        .text("CLAUDE.md")
        .unwrap()
        .replace("Use ECS.", "Use OOP.");
    let change = FileChange::write("CLAUDE.md", edited.into_bytes(), false);
    project
        .write_all(&WritePlan::new(vec![change]).unwrap())
        .unwrap();
    project
}

#[test]
fn a_conflicts_markers_and_the_owners_side_are_marked_as_in_the_file() {
    let project = edited_where_the_library_changed();
    let mut draft = start_draft(&project, C2).unwrap();
    draft
        .pins
        .insert("game-code".to_string(), TemplatePin::Commit(C2.to_string()));

    let preview = preview_at(&project, &draft, C2);

    let claude = previewed(&preview, "CLAUDE.md");
    assert!(claude.file.conflicted);
    assert_eq!(mark_of(claude, "Use OOP."), &LineMark::Existing);
    assert_eq!(mark_of(claude, "Use ECS and tests."), &layer("game-code"));
    let content = String::from_utf8(claude.file.content.clone().unwrap()).unwrap();
    let marked = content.lines().zip(&claude.marks);
    let markers: Vec<_> = marked
        .filter(|(line, _)| line.starts_with("<<<<<<<"))
        .collect();
    assert!(!markers.is_empty(), "{content}");
    assert!(markers.iter().all(|(_, mark)| *mark == &LineMark::Existing));
}
