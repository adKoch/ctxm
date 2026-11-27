use ctxm_core::library::{FileState, ReviewedFile, TemplateFile};

use super::{release_file, FileMode};

fn state(executable: bool) -> Option<FileState> {
    Some(FileState {
        bytes: b"#!/bin/sh\n".to_vec(),
        executable,
    })
}

fn run_sh(before: Option<FileState>, after: Option<FileState>) -> ReviewedFile {
    ReviewedFile {
        file: TemplateFile::Fragment("coding/run.sh".to_string()),
        before,
        after,
    }
}

// catches: a release that only takes a file's executable mark away shown as `plain`, so neither
// the review, the record nor the diff (which compares content alone) tells the owner.
#[test]
fn a_mark_taken_away_is_cleared_and_a_mark_given_is_executable() {
    assert_eq!(
        FileMode::of(&run_sh(state(true), state(false))),
        FileMode::Cleared
    );
    assert_eq!(
        FileMode::of(&run_sh(state(false), state(true))),
        FileMode::Executable
    );
    assert_eq!(FileMode::of(&run_sh(None, state(false))), FileMode::Plain);
    assert_eq!(
        release_file(&run_sh(state(true), state(false))),
        "release-file\tfragment\tcoding/run.sh\tmodify\tcleared"
    );
}
