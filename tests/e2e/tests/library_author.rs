//! A template written from scratch, stored as one library commit (TSK-082, REQ-004 §4) and then
//! read by the CLI like any other.

use ctxm_core::library::Library;
use std::collections::BTreeMap;

use ctxm_core::library::{
    plan_new_template, AuthorRequest, AuthoredEntry, AuthoredFile, FragmentSource, LibraryWriter,
    WrittenFragment,
};
use ctxm_e2e::claude_library::claude_workflow_library;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of, Sandbox};

fn written(target: &str, content: &str, executable: bool) -> AuthoredEntry {
    AuthoredEntry::File(AuthoredFile {
        target: target.to_string(),
        merge_type: None,
        render: false,
        fragment: FragmentSource::Written(WrittenFragment {
            path: target.to_string(),
            bytes: content.as_bytes().to_vec(),
            executable,
        }),
    })
}

fn notes() -> AuthorRequest {
    AuthorRequest {
        name: "notes".to_string(),
        description: Some("Notes for every project".to_string()),
        variables: BTreeMap::new(),
        entries: vec![
            AuthoredEntry::Link("claude-base".to_string()),
            written("NOTES.md", "# Notes\n", false),
            written("hooks/check.sh", "#!/bin/sh\nexit 0\n", true),
        ],
    }
}

#[test]
fn a_new_template_is_one_commit_that_the_cli_lists_and_shows() {
    let (library, read_at) = claude_workflow_library();
    let plan = plan_new_template(Library::of(&library.open()), &notes()).unwrap();

    library.open().store_template(&plan, &read_at).unwrap();

    assert_eq!(library.commit_count(), 2);
    let status = library.status_lines();
    assert!(status.is_empty(), "{status:?}");
    let sandbox = Sandbox::with_empty_home();
    let environment = [("CTXM_LIBRARY", library.path())];
    let listed = sandbox.run_with(&["templates"], &environment);
    assert_eq!(exit_code(&listed), 0, "{}", stderr_of(&listed));
    assert!(stdout_of(&listed).contains("notes"));
    let shown = sandbox.run_with(&["--porcelain", "show", "notes"], &environment);
    assert_eq!(exit_code(&shown), 0, "{}", stderr_of(&shown));
    let shown = stdout_of(&shown);
    assert!(
        shown.contains("NOTES.md") && shown.contains("hooks/check.sh"),
        "{shown}"
    );
}
