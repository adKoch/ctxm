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

#[test]
fn an_answer_is_one_line_without_its_line_break() {
    let mut input: &[u8] = b"d\ny\r\n";
    assert_eq!(read_answer(&mut input), Ok(Some("d".to_string())));
    assert_eq!(read_answer(&mut input), Ok(Some("y\r".to_string())));
    assert_eq!(read_answer(&mut input), Ok(None));
}

#[test]
fn an_answer_without_a_line_break_or_in_invalid_utf8_is_still_read() {
    let mut input: &[u8] = b"\xffy";
    assert_eq!(read_answer(&mut input), Ok(Some("\u{fffd}y".to_string())));
}
