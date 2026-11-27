use ctxm_core::library::{FileState, ReviewedFile, TemplateFile};

use super::{release_file, released_mode};
use crate::porcelain::FileMode;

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
        marks: Vec::new(),
    }
}

// catches: a release that only takes a file's executable mark away shown as `plain`, so neither
// the review, the record nor the diff (which compares content alone) tells the owner.
#[test]
fn a_mark_taken_away_is_cleared_and_a_mark_given_is_executable() {
    assert_eq!(
        released_mode(&run_sh(state(true), state(false))),
        FileMode::Cleared
    );
    assert_eq!(
        released_mode(&run_sh(state(false), state(true))),
        FileMode::Executable
    );
    assert_eq!(released_mode(&run_sh(None, state(false))), FileMode::Plain);
    assert_eq!(
        release_file(&run_sh(state(true), state(false))),
        ["release-file\tfragment\tcoding/run.sh\tmodify\tcleared"]
    );
}

// catches: a removed executable file recorded as `plain` or `cleared`, though `docs/cli.md`
// gives a removed file the mark it has at the latest version.
#[test]
fn a_removed_file_keeps_the_mark_it_had_at_the_latest_version() {
    assert_eq!(
        released_mode(&run_sh(state(true), None)),
        FileMode::Executable
    );
    assert_eq!(released_mode(&run_sh(state(false), None)), FileMode::Plain);
}
