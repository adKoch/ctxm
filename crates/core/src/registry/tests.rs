use super::*;

fn two_projects() -> Registry {
    let mut registry = Registry::default();
    registry.register("rust", "/home/me/cli");
    registry.register("rust", "/home/me/api");
    registry
}

#[test]
fn a_project_registered_twice_is_listed_once_in_path_order() {
    let mut registry = two_projects();
    registry.register("rust", "/home/me/cli");
    assert_eq!(registry.projects("rust"), ["/home/me/api", "/home/me/cli"]);
}

#[test]
fn an_unregistered_project_is_no_longer_listed_and_the_others_stay() {
    let mut registry = two_projects();
    registry.unregister("rust", "/home/me/cli");
    assert_eq!(registry.projects("rust"), ["/home/me/api"]);
}

#[test]
fn a_template_left_without_projects_is_not_rendered() {
    let mut registry = two_projects();
    registry.unregister("rust", "/home/me/cli");
    registry.unregister("rust", "/home/me/api");
    registry.unregister("go", "/home/me/api");
    assert_eq!(registry, Registry::default());
    assert!(!render_registry(&registry).contains("rust"));
}

fn two_templates_three_projects() -> Registry {
    let mut registry = two_projects();
    registry.register("game", "/home/me/game");
    registry.register("game", "/home/me/api");
    registry
}

#[test]
fn every_project_comes_once_in_path_order_with_its_templates() {
    let registry = two_templates_three_projects();

    let listed = registry.every_project();

    let expected = [
        RegisteredProject {
            path: "/home/me/api",
            templates: vec!["game", "rust"],
        },
        RegisteredProject {
            path: "/home/me/cli",
            templates: vec!["rust"],
        },
        RegisteredProject {
            path: "/home/me/game",
            templates: vec!["game"],
        },
    ];
    assert_eq!(listed, expected);
}

#[test]
fn every_project_is_listed_alike_whatever_the_order_of_registering() {
    let mut registry = Registry::default();
    registry.register("rust", "/home/me/api");
    registry.register("game", "/home/me/game");
    registry.register("rust", "/home/me/cli");
    registry.register("game", "/home/me/api");

    assert_eq!(
        registry.every_project(),
        two_templates_three_projects().every_project()
    );
}

#[test]
fn an_empty_registry_lists_no_project() {
    assert!(Registry::default().every_project().is_empty());
    let mut emptied = two_projects();
    emptied.unregister("rust", "/home/me/api");
    emptied.unregister("rust", "/home/me/cli");
    assert!(emptied.every_project().is_empty());
}

#[test]
fn a_template_never_applied_has_no_projects() {
    assert!(two_projects().projects("go").is_empty());
    assert!(!two_projects().contains("go", "/home/me/cli"));
}

#[test]
fn the_rendered_text_reads_back_as_the_same_registry() {
    let text = render_registry(&two_projects());
    assert!(text.starts_with("version = 1\n"), "{text}");
    assert_eq!(parse_registry(&text), Ok(two_projects()));
}

#[test]
fn a_registry_without_templates_is_empty() {
    assert_eq!(parse_registry("version = 1\n"), Ok(Registry::default()));
}

#[test]
fn another_version_is_refused_by_number() {
    let error = parse_registry("version = 2\n[templates]\n").expect_err("refused");
    assert_eq!(error, RegistryError::UnsupportedVersion(2));
}

#[test]
fn a_relative_project_path_is_refused() {
    let error =
        parse_registry("version = 1\n[templates]\nrust = [\"api\"]\n").expect_err("refused");
    assert_eq!(
        error.to_string(),
        "it is invalid: the project path \"api\" is not absolute"
    );
}

#[test]
fn text_that_is_not_a_registry_names_the_line_escaped() {
    let error = parse_registry("version = 1\n[templates]\nrust = 3\x1b\n").expect_err("refused");
    let message = error.to_string();
    assert!(message.contains("line 3"), "{message}");
    assert!(!message.contains('\x1b'), "{message}");
}

#[test]
fn an_unknown_key_is_refused() {
    let error = parse_registry("version = 1\nhistory = []\n").expect_err("refused");
    assert!(matches!(error, RegistryError::Unreadable(_)), "{error}");
}
