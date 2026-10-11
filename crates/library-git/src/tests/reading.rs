use ctxm_core::library::{flatten, LibraryStore};

use super::builder::TestRepository;

const REWRITTEN_TEMPLATE: &str =
    "[[entry]]\nfragment = \"rust/CLAUDE.md\"\ntarget = \"CLAUDE.md\"\n";

fn repository_changed_after_first_commit() -> (TestRepository, String) {
    let repository = TestRepository::from_fixtures();
    let first = repository.library().commit();
    repository.write("local/templates/rust/template.toml", REWRITTEN_TEMPLATE);
    repository.write("local/fragments/rust/CLAUDE.md", "changed later");
    repository.commit_all("change rust");
    (repository, first)
}

#[test]
fn a_template_is_read_as_it_was_at_the_pinned_commit() {
    let (repository, first) = repository_changed_after_first_commit();

    let flattened = flatten(&repository.library_at(&first), "rust").unwrap();

    assert_eq!(flattened.variables["test-command"], "cargo test");
    assert_eq!(flattened.entries.len(), 5);
}

#[test]
fn fragment_contents_are_the_pinned_commits_bytes() {
    let (repository, first) = repository_changed_after_first_commit();

    let pinned = repository
        .library_at(&first)
        .read_fragment("rust/CLAUDE.md")
        .unwrap()
        .unwrap();
    let current = repository
        .library()
        .read_fragment("rust/CLAUDE.md")
        .unwrap()
        .unwrap();

    assert_ne!(pinned, current);
    assert_eq!(current, b"changed later");
}

#[test]
fn the_current_commit_sees_the_latest_commit_of_a_template() {
    let (repository, _first) = repository_changed_after_first_commit();

    let template = repository.library().read_template("rust").unwrap();

    assert_eq!(template.as_deref(), Some(REWRITTEN_TEMPLATE));
}

#[test]
fn uncommitted_and_untracked_files_are_not_seen() {
    let repository = TestRepository::from_fixtures();
    repository.write(
        "local/templates/rust/template.toml",
        "modified, not committed",
    );
    repository.write("local/templates/untracked/template.toml", "");
    repository.write("local/fragments/untracked.md", "x");

    let library = repository.library();

    assert_ne!(
        library.read_template("rust").unwrap().unwrap(),
        "modified, not committed"
    );
    assert_eq!(library.read_template("untracked").unwrap(), None);
    assert!(!library.fragment_exists("untracked.md").unwrap());
    assert!(!library
        .list_templates()
        .unwrap()
        .contains(&"untracked".to_string()));
}

#[test]
fn a_missing_template_or_fragment_is_none_not_an_error() {
    let repository = TestRepository::from_fixtures();
    let library = repository.library();

    assert_eq!(library.read_template("nope").unwrap(), None);
    assert_eq!(library.read_fragment("nope/x.md").unwrap(), None);
    assert!(!library.fragment_exists("nope/x.md").unwrap());
}

#[test]
fn a_fragment_directory_exists_but_has_no_bytes() {
    let repository = TestRepository::from_fixtures();
    let library = repository.library();

    assert!(library.fragment_exists("rust").unwrap());
    assert_eq!(library.read_fragment("rust").unwrap(), None);
}

#[test]
fn a_fragment_path_through_a_file_is_missing() {
    let repository = TestRepository::from_fixtures();
    let library = repository.library();

    assert!(!library.fragment_exists("rust/CLAUDE.md/deeper").unwrap());
}
