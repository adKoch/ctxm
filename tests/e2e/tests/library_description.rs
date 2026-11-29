//! A template's description saved as one library commit and read back (TSK-070, REQ-003 §2.3),
//! and the CLI working on a library whose descriptions span several lines.

use ctxm_core::library::{LibraryStore, LibraryWriter, Manifest, WriteError};
use ctxm_e2e::claude_library::claude_workflow_library;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of, Sandbox};
use ctxm_e2e::library_repo::fragment_path;

const DESCRIPTION: &str = "# Rust\r\n\nThe base workflow plus:\n\n| tool | why |\n|---|---|\n\
| `cargo` | \"build\" \\ test |\n\n\u{1b}[31mnot red\u{202E}\n\"\"\"";

#[test]
fn a_saved_description_reads_back_exactly_and_the_cli_still_reads_the_library() {
    let (library, commit) = claude_workflow_library();

    let saved = library
        .open()
        .store_description("rust", &commit, DESCRIPTION)
        .unwrap();

    assert_eq!(library.commit_count(), 2);
    let text = library
        .open_at(&saved)
        .read_template("rust")
        .unwrap()
        .unwrap();
    let description = Manifest::parse("rust", &text).unwrap().description;
    assert_eq!(description.as_deref(), Some(DESCRIPTION));
    assert!(
        library.status_lines().is_empty(),
        "{:?}",
        library.status_lines()
    );
    let sandbox = Sandbox::with_empty_home();
    let environment = [("CTXM_LIBRARY", library.path())];
    for arguments in [
        &["templates"][..],
        &["show", "rust"],
        &["--porcelain", "templates"],
        &["--porcelain", "show", "rust"],
    ] {
        let output = sandbox.run_with(arguments, &environment);
        assert_eq!(
            exit_code(&output),
            0,
            "{arguments:?}: {}",
            stderr_of(&output)
        );
        assert!(!stdout_of(&output).contains('\u{1b}'), "{arguments:?}");
    }
}

#[test]
fn a_save_read_before_the_library_moved_on_is_refused() {
    let (library, read_at) = claude_workflow_library();
    library.write(&fragment_path("later.md"), b"later");
    let current = library.commit_all("someone else");

    let error = library
        .open()
        .store_description("rust", &read_at, DESCRIPTION)
        .unwrap_err();

    assert_eq!(error, WriteError::Stale { read_at, current });
    assert_eq!(library.commit_count(), 2);
}
