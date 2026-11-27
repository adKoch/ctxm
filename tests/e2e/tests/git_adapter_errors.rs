//! The git adapter refuses what it cannot read, with errors that name the path or commit (TSK-012).

use ctxm_core::library::flatten;
use ctxm_core::library::Library;
use ctxm_e2e::claude_library::claude_workflow_library;
use ctxm_e2e::library_repo::LibraryRepo;
use ctxm_library_git::{GitLibrary, OpenError};

#[test]
fn a_path_that_is_not_a_repository_is_a_clear_error() {
    let directory = tempfile::tempdir().unwrap();
    let error = GitLibrary::open(directory.path())
        .err()
        .expect("not a repo");
    assert!(matches!(error, OpenError::NotARepository { .. }));
    assert!(error
        .to_string()
        .contains(&directory.path().to_string_lossy().to_string()));
    let missing = directory.path().join("nope\u{1b}[2J");
    let message = GitLibrary::open(&missing)
        .err()
        .expect("missing")
        .to_string();
    assert!(
        !message.contains('\u{1b}'),
        "terminal escape reached the message: {message:?}"
    );
}

#[test]
fn a_missing_or_malformed_commit_is_a_clear_error_naming_it() {
    let (library, _) = claude_workflow_library();
    let absent = "0123456789abcdef0123456789abcdef01234567";
    let error = GitLibrary::open_at(library.path(), absent)
        .err()
        .expect("unknown");
    assert!(matches!(error, OpenError::UnknownCommit { .. }) && error.to_string().contains(absent));
    for text in ["zzzz", "abc", "not a commit\n\u{1b}[31m"] {
        let error = GitLibrary::open_at(library.path(), text)
            .err()
            .expect("refused");
        assert!(
            !error.to_string().contains('\u{1b}') && !error.to_string().contains('\n'),
            "{error}"
        );
    }
}

#[test]
fn a_repository_without_any_commit_cannot_be_opened_at_head() {
    let library = LibraryRepo::init();
    let error = GitLibrary::open(library.path()).err().expect("empty");
    assert!(matches!(error, OpenError::UnknownCommit { .. }), "{error}");
}

#[test]
fn a_non_utf8_template_toml_is_an_error_not_a_lossy_read() {
    let library = LibraryRepo::init();
    library.write(
        "local/templates/t/template.toml",
        b"[template]\ndescription = \"caf\xe9\"\n",
    );
    library.commit_all("latin1");
    assert!(flatten(Library::of(&library.open()), "t").is_err());
}
