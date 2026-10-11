use super::*;

fn with_home() -> Environment {
    Environment {
        home: Some(PathBuf::from("/home/user")),
        ..Environment::default()
    }
}

#[test]
fn the_default_library_lives_under_the_home_directory() {
    let library = with_home().default_library().unwrap();
    assert_eq!(
        library,
        PathBuf::from("/home/user/.local/share/ctxm/library")
    );
}

#[test]
fn xdg_data_home_replaces_the_local_share_directory() {
    let environment = Environment {
        xdg_data_home: Some(PathBuf::from("/data")),
        ..with_home()
    };
    let library = environment.default_library().unwrap();
    assert_eq!(library, PathBuf::from("/data/ctxm/library"));
}

#[test]
fn a_relative_xdg_directory_is_ignored() {
    let environment = Environment {
        xdg_config_home: Some(PathBuf::from("relative")),
        ..with_home()
    };
    let file = environment.config_file().unwrap();
    assert_eq!(file, PathBuf::from("/home/user/.config/ctxm/config.toml"));
}

#[test]
fn without_a_home_directory_the_default_is_an_error() {
    assert_eq!(
        Environment::default().default_library(),
        Err(CliError::NoHomeDirectory)
    );
}
