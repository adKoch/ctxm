use ctxm_core::library::LibraryError;

use super::*;

fn unread_by_a_long_cycle() -> PlanClashes {
    let path = (0..1_000).map(|step| format!("template{step}")).collect();
    PlanClashes::Unread(LibraryError::Cycle { path })
}

// catches: a library error quoting a long source making the note an unbounded stderr line.
#[test]
fn the_reason_of_an_unread_note_is_cut() {
    let note = unread_note(&unread_by_a_long_cycle(), None).expect("a note");
    assert!(
        note.starts_with("note: version clashes left out: templates link"),
        "{note}"
    );
    assert!(note.ends_with("...") && note.len() < 400, "{}", note.len());
}

// catches: `update --all`'s note on stderr not saying which project's clashes were left out.
#[test]
fn the_unread_note_of_a_turn_names_its_project() {
    let note = unread_note(&unread_by_a_long_cycle(), Some("/work/game")).expect("a note");
    assert!(
        note.starts_with("note: version clashes left out in project \"/work/game\": "),
        "{note}"
    );
}

// catches: a plan whose clashes were read getting a "left out" note, as if they were not.
#[test]
fn clashes_that_were_read_give_no_note() {
    assert_eq!(
        unread_note(&PlanClashes::Read(Vec::new()), Some("/work/game")),
        None
    );
}
