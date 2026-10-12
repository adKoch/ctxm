//! Saving an update: files left as they are, and files the history stops managing.

use super::applied_history;
use crate::history::{
    compose_update, FileAction, FileChange, HistoryError, Release, ReleasedFile, RenderedCopy,
    UpdatedFiles,
};

fn change<'a>(changes: &'a [FileChange], path: &str) -> Option<&'a FileAction> {
    let found = changes.iter().find(|change| change.path == path);
    found.map(|change| &change.action)
}

fn without_claude_md() -> crate::history::History {
    let mut history = applied_history();
    history.files.retain(|file| file.path != "CLAUDE.md");
    history
}

#[test]
fn an_untouched_file_gets_only_its_new_rendered_copy() {
    let files = UpdatedFiles {
        untouched: vec![RenderedCopy {
            path: "CLAUDE.md".to_string(),
            rendered: b"new".to_vec(),
        }],
        ..UpdatedFiles::default()
    };

    let plan = compose_update(&applied_history(), &files).unwrap();

    assert_eq!(change(plan.changes(), "CLAUDE.md"), None);
    let rendered = change(plan.changes(), ".ctxm/rendered/CLAUDE.md");
    let expected = FileAction::Write {
        bytes: b"new".to_vec(),
        executable: false,
    };
    assert_eq!(rendered, Some(&expected));
}

#[test]
fn a_released_file_loses_its_copies_and_goes_as_its_release_says() {
    let release = |file| UpdatedFiles {
        released: vec![ReleasedFile {
            path: "CLAUDE.md".to_string(),
            file,
        }],
        ..UpdatedFiles::default()
    };
    let restore = Release::Restore {
        bytes: b"mine".to_vec(),
        executable: true,
        original_flag: false,
    };

    for (file, expected) in [
        (Release::Remove, Some(FileAction::Remove)),
        (
            restore,
            Some(FileAction::Write {
                bytes: b"mine".to_vec(),
                executable: true,
            }),
        ),
        (Release::Keep, None),
    ] {
        let plan = compose_update(&without_claude_md(), &release(file)).unwrap();
        assert_eq!(change(plan.changes(), "CLAUDE.md"), expected.as_ref());
        let copies = [".ctxm/rendered/CLAUDE.md", ".ctxm/base/CLAUDE.md"];
        for copy in copies {
            assert_eq!(change(plan.changes(), copy), Some(&FileAction::Remove));
        }
    }
}

#[test]
fn a_released_file_the_history_still_lists_is_refused() {
    let files = UpdatedFiles {
        released: vec![ReleasedFile {
            path: "CLAUDE.md".to_string(),
            file: Release::Keep,
        }],
        ..UpdatedFiles::default()
    };

    let error = compose_update(&applied_history(), &files).unwrap_err();

    assert!(matches!(error, HistoryError::Inconsistent { .. }));
}

#[test]
fn an_untouched_file_the_history_does_not_list_is_refused() {
    let files = UpdatedFiles {
        untouched: vec![RenderedCopy {
            path: "OTHER.md".to_string(),
            rendered: Vec::new(),
        }],
        ..UpdatedFiles::default()
    };

    let error = compose_update(&applied_history(), &files).unwrap_err();

    assert!(matches!(error, HistoryError::Inconsistent { .. }));
}

#[test]
fn only_a_restore_of_a_recorded_plain_original_clears_the_executable_bit() {
    let clears = |executable, original_flag| {
        let release = Release::Restore {
            bytes: b"mine".to_vec(),
            executable,
            original_flag,
        };
        let files = UpdatedFiles {
            released: vec![ReleasedFile {
                path: "CLAUDE.md".to_string(),
                file: release,
            }],
            ..UpdatedFiles::default()
        };
        let plan = compose_update(&without_claude_md(), &files).unwrap();
        let found = plan.changes().iter().find(|c| c.path == "CLAUDE.md");
        found.unwrap().clears_executable()
    };

    assert!(clears(false, true));
    assert!(!clears(false, false));
    assert!(!clears(true, true));
}
