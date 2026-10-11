use super::*;

fn environment_in(home: &tempfile::TempDir) -> Environment {
    Environment {
        home: Some(home.path().to_path_buf()),
        ..Environment::default()
    }
}

fn configure(environment: &Environment, library: &str) {
    let file = environment.config_file().unwrap();
    config::write_library(&file, std::path::Path::new(library)).unwrap();
}

#[test]
fn without_configuration_the_default_is_used() {
    let home = tempfile::tempdir().unwrap();
    let location = resolve(&environment_in(&home)).unwrap();
    assert_eq!(location.origin, Origin::Default);
    assert!(location.path.ends_with(".local/share/ctxm/library"));
}

#[test]
fn the_config_file_beats_the_default() {
    let home = tempfile::tempdir().unwrap();
    let environment = environment_in(&home);
    configure(&environment, "/configured");
    let location = resolve(&environment).unwrap();
    assert_eq!(
        location,
        LibraryLocation::new("/configured".into(), Origin::Config)
    );
}

#[test]
fn the_environment_beats_the_config_file() {
    let home = tempfile::tempdir().unwrap();
    let mut environment = environment_in(&home);
    configure(&environment, "/configured");
    environment.library = Some(PathBuf::from("/from-environment"));
    let location = resolve(&environment).unwrap();
    assert_eq!(location.origin, Origin::Environment);
    assert_eq!(location.path, PathBuf::from("/from-environment"));
}
