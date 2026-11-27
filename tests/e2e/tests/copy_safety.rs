//! A copy that cannot be made leaves the library, its index and the working tree exactly as they were (TSK-022).

use ctxm_core::library::Library;
use ctxm_core::library::{compose_copy, LibraryWriter, WriteError};
use ctxm_e2e::claude_library::claude_workflow_library;
use ctxm_e2e::copy_support::{
    assert_unchanged, copy_request as request, plan_for_my_game, snapshot,
};

#[test]
fn an_existing_name_a_bad_name_or_a_missing_source_composes_nothing() {
    let (library, commit) = claude_workflow_library();
    let before = snapshot(&library);
    let opened = library.open();
    let bad_names = [
        "rust",
        "../x",
        "a\\b",
        "/abs",
        "x\u{202e}y",
        "with\nnewline",
        "",
        "a//b",
        "trailing.",
    ];
    for name in bad_names {
        let error =
            compose_copy(Library::of(&opened), &request(name, &["rust"], &commit)).expect_err(name);
        assert!(
            !error.to_string().contains('\n') || name.is_empty(),
            "{name:?}: {error}"
        );
    }
    let missing = compose_copy(
        Library::of(&opened),
        &request("n", &["rust", "ghost"], &commit),
    )
    .expect_err("missing");
    assert!(missing.to_string().contains("ghost"), "{missing}");
    assert!(compose_copy(Library::of(&opened), &request("n", &[], &commit)).is_err());
    assert!(compose_copy(
        Library::of(&opened),
        &request("n", &["rust", "rust"], &commit)
    )
    .is_err());
    assert_unchanged(&library, &before);
}

#[test]
fn a_taken_fragment_path_in_the_working_tree_refuses_the_whole_copy() {
    let (library, _) = claude_workflow_library();
    let opened = library.open();
    let plan = plan_for_my_game(&opened);
    library.write(
        "local/fragments/my-game/rust/CLAUDE.md",
        b"someone else's untracked file\n",
    );
    let before = snapshot(&library);
    assert!(matches!(
        opened.store_copy(&plan),
        Err(WriteError::Occupied(_))
    ));
    assert_unchanged(&library, &before);
    assert_eq!(
        std::fs::read(
            library
                .path()
                .join("local/fragments/my-game/rust/CLAUDE.md")
        )
        .unwrap(),
        b"someone else's untracked file\n"
    );
}

#[test]
fn a_staged_file_at_a_new_path_refuses_the_copy_and_stays_staged() {
    let (library, _) = claude_workflow_library();
    let opened = library.open();
    let plan = plan_for_my_game(&opened);
    library.write("local/templates/my-game/template.toml", b"mine\n");
    library.stage("local/templates/my-game/template.toml");
    let before = snapshot(&library);
    assert!(matches!(
        opened.store_copy(&plan),
        Err(WriteError::Occupied(_))
    ));
    assert_unchanged(&library, &before);
}

#[test]
fn a_template_committed_after_the_pin_is_not_overwritten() {
    let (library, commit) = claude_workflow_library();
    let pinned = library.open_at(&commit);
    let plan = plan_for_my_game(&pinned);
    library.write(
        "local/templates/my-game/template.toml",
        b"[variables]\nmine = \"1\"\n",
    );
    library.commit_all("someone made my-game meanwhile");
    let before = snapshot(&library);
    assert!(matches!(
        pinned.store_copy(&plan),
        Err(WriteError::Occupied(_))
    ));
    assert_unchanged(&library, &before);
}

#[test]
fn a_symlink_on_the_way_is_never_written_through() {
    let (library, _) = claude_workflow_library();
    let opened = library.open();
    let plan = plan_for_my_game(&opened);
    let outside = tempfile::tempdir().unwrap();
    library.symlink("local/fragments/my-game", &outside.path().to_string_lossy());
    let before = snapshot(&library);
    assert!(opened.store_copy(&plan).is_err());
    assert_unchanged(&library, &before);
    assert_eq!(
        std::fs::read_dir(outside.path()).unwrap().count(),
        0,
        "nothing written outside"
    );
}

#[test]
fn a_dangling_symlink_at_a_new_path_counts_as_taken() {
    let (library, _) = claude_workflow_library();
    let opened = library.open();
    let plan = plan_for_my_game(&opened);
    library.symlink("local/templates/my-game", "/nonexistent/target");
    let before = snapshot(&library);
    assert!(opened.store_copy(&plan).is_err());
    assert_unchanged(&library, &before);
}
