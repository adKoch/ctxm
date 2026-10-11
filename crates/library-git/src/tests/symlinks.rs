//! Symlinks are never followed out of, or within, the library (library path probes).

#![cfg(unix)]

use ctxm_core::library::{escaped, LibraryStore};

use super::builder::TestRepository;

fn library_with_symlinks() -> TestRepository {
    let repository = TestRepository::from_fixtures();
    repository.write("outside/secret.md", "secret");
    repository.symlink("local/fragments/leak.md", "../../outside/secret.md");
    repository.symlink("local/fragments/linked-dir", "rust");
    repository.symlink(
        "local/templates/linked/template.toml",
        "../rust/template.toml",
    );
    repository.commit_all("symlinks");
    repository
}

#[test]
fn a_symlink_as_a_fragment_is_refused_with_its_path() {
    let repository = library_with_symlinks();
    let library = repository.library();

    let error = library.read_fragment("leak.md").unwrap_err();

    assert!(error.0.contains("\"local/fragments/leak.md\" is a symlink"));
    assert!(library.fragment_exists("leak.md").is_err());
}

#[test]
fn a_symlinked_fragment_with_a_hostile_name_is_named_as_the_preview_prints_it() {
    let hostile = "it's \"a\"\x1b[31m\u{202E}.md";
    let repository = TestRepository::from_fixtures();
    repository.symlink(&format!("local/fragments/{hostile}"), "rust");
    repository.commit_all("hostile symlink");

    let error = repository.library().read_fragment(hostile).unwrap_err();

    let shown = escaped(&format!("local/fragments/{hostile}"));
    assert!(
        error.0.contains(&format!("\"{shown}\" is a symlink")),
        "{}",
        error.0
    );
}

#[test]
fn a_path_through_a_symlinked_directory_is_missing() {
    let repository = library_with_symlinks();
    let library = repository.library();

    assert_eq!(library.read_fragment("linked-dir/CLAUDE.md").unwrap(), None);
}

#[test]
fn a_symlinked_template_file_is_refused_and_not_listed() {
    let repository = library_with_symlinks();
    let library = repository.library();

    assert!(library.read_template("linked").is_err());
    assert!(!library
        .list_templates()
        .unwrap()
        .contains(&"linked".to_string()));
}
