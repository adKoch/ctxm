use super::*;

fn config_in(directory: &tempfile::TempDir) -> PathBuf {
    directory.path().join("ctxm").join("config.toml")
}

#[test]
fn a_missing_file_names_no_library() {
    let directory = tempfile::tempdir().unwrap();
    assert_eq!(read_library(&config_in(&directory)), Ok(None));
}

#[test]
fn a_written_library_is_read_back() {
    let directory = tempfile::tempdir().unwrap();
    let file = config_in(&directory);
    write_library(&file, Path::new("/srv/library")).unwrap();
    assert_eq!(read_library(&file), Ok(Some(PathBuf::from("/srv/library"))));
}

#[test]
fn other_keys_and_comments_survive_a_write() {
    let directory = tempfile::tempdir().unwrap();
    let file = config_in(&directory);
    write_library(&file, Path::new("/a")).unwrap();
    let kept = format!("# mine\nother = 1\n{}", fs::read_to_string(&file).unwrap());
    fs::write(&file, kept).unwrap();
    write_library(&file, Path::new("/b")).unwrap();
    let text = fs::read_to_string(&file).unwrap();
    assert!(
        text.contains("# mine") && text.contains("other = 1"),
        "{text}"
    );
    assert_eq!(read_library(&file), Ok(Some(PathBuf::from("/b"))));
}

// catches: a write of `library` that drops the comment and blank line above the key.
#[test]
fn only_the_value_of_library_changes_in_a_write() {
    let (_directory, file) = write_raw("other = 1\n\n# where my library lives\nlibrary = \"/a\"\n");
    write_library(&file, Path::new("/b")).unwrap();
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "other = 1\n\n# where my library lives\nlibrary = \"/b\"\n"
    );
}

// catches: a write of `library` that drops the comment after the value.
#[test]
fn a_comment_after_the_value_survives_a_write() {
    assert_written_as("library = \"/a\" # note\n", "library = \"/b\" # note\n");
}

// catches: a write of `library` that turns a file's CRLF line ends into LF.
#[test]
fn crlf_line_ends_survive_a_write() {
    assert_written_as(
        "# top\r\nlibrary = \"/a\"  # note\r\nother = 1\r\n",
        "# top\r\nlibrary = \"/b\"  # note\r\nother = 1\r\n",
    );
}

// catches: a write of `library` that rewrites a quoted key bare.
#[test]
fn a_quoted_key_survives_a_write() {
    assert_written_as(
        "\"library\" = \"/a\" # note\n",
        "\"library\" = \"/b\" # note\n",
    );
}

// catches: one CRLF in a file with LF line ends turning every line end of it into CRLF.
#[test]
fn a_file_with_mixed_line_ends_is_not_turned_to_crlf() {
    let (_directory, file) = write_raw("# top\r\nlibrary = \"/a\"\nother = 1\n");
    write_library(&file, Path::new("/b")).unwrap();
    let text = fs::read_to_string(&file).unwrap();
    assert!(text.ends_with("library = \"/b\"\nother = 1\n"), "{text:?}");
}

// catches: a `[library]` table replaced by a path, dropping the keys it holds.
#[test]
fn a_library_table_is_refused_and_the_file_is_unchanged() {
    for before in [
        "[library]\npath = \"/a\"\n",
        "[[library]]\n",
        "library = { path = 1 }\n",
    ] {
        let (_directory, file) = write_raw(before);
        let error = write_library(&file, Path::new("/b"))
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("is a table") && !error.contains('\n'),
            "{error}"
        );
        assert_eq!(fs::read_to_string(&file).unwrap(), before);
    }
}

// catches: a write that replaces a symbolic link to the config with a file of its own, or
// leaves its staged file beside it.
#[cfg(unix)]
#[test]
fn a_write_through_a_symbolic_link_replaces_the_file_it_points_to() {
    let (directory, real) = write_raw("library = \"/a\"\n");
    let link = directory.path().join("link.toml");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    write_library(&link, Path::new("/b")).unwrap();
    assert!(fs::symlink_metadata(&link)
        .unwrap()
        .file_type()
        .is_symlink());
    assert_eq!(fs::read_to_string(&real).unwrap(), "library = \"/b\"\n");
    let folder = fs::read_dir(real.parent().unwrap()).unwrap().count();
    assert_eq!(folder, 1, "only config.toml");
}

// catches: a config the user keeps private made readable by others when it is replaced.
#[cfg(unix)]
#[test]
fn a_write_keeps_the_files_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let (_directory, file) = write_raw("library = \"/a\"\n");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    write_library(&file, Path::new("/b")).unwrap();
    let mode = fs::metadata(&file).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

fn assert_written_as(before: &str, after: &str) {
    let (_directory, file) = write_raw(before);
    write_library(&file, Path::new("/b")).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), after);
}

fn write_raw(text: &str) -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let file = config_in(&directory);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, text).unwrap();
    (directory, file)
}

#[test]
fn an_empty_library_value_counts_as_unset() {
    let (_directory, file) = write_raw("library = \"\"\n");
    assert_eq!(read_library(&file), Ok(None));
}

#[test]
fn a_relative_library_path_is_refused_naming_the_file() {
    let (_directory, file) = write_raw("library = \"lib\"\n");
    let error = read_library(&file).unwrap_err().to_string();
    assert!(
        error.contains("config.toml") && error.contains("absolute"),
        "{error}"
    );
}

#[test]
fn a_broken_file_is_an_error_and_is_not_overwritten() {
    let directory = tempfile::tempdir().unwrap();
    let file = config_in(&directory);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "library = [").unwrap();
    assert!(write_library(&file, Path::new("/a")).is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), "library = [");
}

#[cfg(unix)]
mod files;
mod staged;
