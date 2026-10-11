use ctxm_core::library::LibraryStore;

use super::builder::TestRepository;

#[test]
fn templates_of_the_local_section_are_listed_sorted() {
    let repository = TestRepository::from_fixtures();
    let library = repository.library();

    let names = library.list_templates().unwrap();

    assert_eq!(names, vec!["claude-base", "game", "rust"]);
}

#[test]
fn templates_are_listed_as_of_the_pinned_commit() {
    let repository = TestRepository::from_fixtures();
    let first = repository.library().commit();
    repository.write("local/templates/later/template.toml", "");
    repository.commit_all("add later");

    assert_eq!(
        repository
            .library_at(&first)
            .list_templates()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(repository.library().list_templates().unwrap().len(), 4);
}

#[test]
fn a_nested_template_is_listed_with_its_path_and_a_folder_without_template_toml_is_not() {
    let repository = TestRepository::empty();
    repository.write("local/templates/group/inner/template.toml", "");
    repository.write("local/templates/notes/readme.md", "not a template");
    repository.commit_all("nested");

    let names = repository.library().list_templates().unwrap();

    assert_eq!(names, vec!["group/inner"]);
}

#[test]
fn names_the_core_refuses_are_not_listed() {
    let repository = TestRepository::empty();
    repository.write("local/templates/fine/template.toml", "");
    repository.write("local/templates/trail./template.toml", "");
    repository.write("local/templates/new\nline/template.toml", "");
    repository.write("local/templates/esc\x1b[31mred/template.toml", "");
    repository.commit_all("hostile names");

    assert_eq!(repository.library().list_templates().unwrap(), vec!["fine"]);
}

#[test]
fn a_library_without_templates_lists_none() {
    let repository = TestRepository::empty();
    repository.write("local/fragments/a.md", "x");
    repository.commit_all("fragments only");

    assert!(repository.library().list_templates().unwrap().is_empty());
}
