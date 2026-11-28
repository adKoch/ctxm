//! The config file as the file system holds it: read-only, behind symbolic links, hard-linked.

use std::os::unix::fs::{symlink, PermissionsExt};

use super::*;

/// The names in the folder of `file`, sorted, to show no staged file was left beside it.
fn names_beside(file: &Path) -> Vec<String> {
    let entries = fs::read_dir(file.parent().unwrap()).unwrap();
    let mut names: Vec<String> = entries
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).unwrap().file_type().is_symlink()
}

// catches: a read-only config replaced by the rename, where 0.7's write refused it.
#[test]
fn a_read_only_config_is_refused_and_left_as_it_was() {
    let (_directory, file) = write_raw("library = \"/a\"\n");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o444)).unwrap();
    let error = write_library(&file, Path::new("/b"))
        .unwrap_err()
        .to_string();
    assert!(
        error.starts_with("cannot write ") && !error.contains('\n'),
        "{error}"
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), "library = \"/a\"\n");
    assert_eq!(
        fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o444
    );
    assert_eq!(names_beside(&file), ["config.toml"]);
}

// catches: a dangling symbolic link to the config replaced by a file of its own.
#[test]
fn a_write_through_a_dangling_link_creates_the_file_it_points_to() {
    let directory = tempfile::tempdir().unwrap();
    let link = config_in(&directory);
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    symlink("kept.toml", &link).unwrap();
    write_library(&link, Path::new("/b")).unwrap();
    assert!(is_link(&link));
    let kept = link.with_file_name("kept.toml");
    assert_eq!(fs::read_to_string(kept).unwrap(), "library = \"/b\"\n");
    assert_eq!(names_beside(&link), ["config.toml", "kept.toml"]);
}

// catches: a dangling link into a folder that does not exist replaced by a file, or a staged
// file left behind.
#[test]
fn a_dangling_link_into_a_missing_folder_is_refused_and_kept() {
    let directory = tempfile::tempdir().unwrap();
    let link = config_in(&directory);
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    symlink("missing/kept.toml", &link).unwrap();
    assert!(write_library(&link, Path::new("/b")).is_err());
    assert!(is_link(&link));
    assert_eq!(names_beside(&link), ["config.toml"]);
}

// catches: a chain of two relative links where the first is replaced, or the end is not written.
#[test]
fn a_write_through_a_chain_of_links_replaces_the_file_at_its_end() {
    let (_directory, real) = write_raw("library = \"/a\"\n");
    let first = real.with_file_name("first.toml");
    let second = real.with_file_name("second.toml");
    symlink("config.toml", &first).unwrap();
    symlink("first.toml", &second).unwrap();
    write_library(&second, Path::new("/b")).unwrap();
    assert!(is_link(&first) && is_link(&second));
    assert_eq!(fs::read_to_string(&real).unwrap(), "library = \"/b\"\n");
    assert_eq!(
        names_beside(&real),
        ["config.toml", "first.toml", "second.toml"]
    );
}

// catches: a loop of links followed for ever, or replaced by a file.
#[test]
fn a_loop_of_links_is_refused_and_kept() {
    let directory = tempfile::tempdir().unwrap();
    let link = config_in(&directory);
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    symlink("other.toml", &link).unwrap();
    symlink("config.toml", link.with_file_name("other.toml")).unwrap();
    assert!(write_library(&link, Path::new("/b")).is_err());
    assert!(is_link(&link));
    assert_eq!(names_beside(&link), ["config.toml", "other.toml"]);
}

// catches: a write in place that changes every name of a hard-linked config, where `docs/cli.md`
// says only the name written to changes.
#[test]
fn a_hard_linked_config_is_replaced_under_its_own_name_only() {
    let (_directory, file) = write_raw("library = \"/a\"\n");
    let other = file.with_file_name("other.toml");
    fs::hard_link(&file, &other).unwrap();
    write_library(&file, Path::new("/b")).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "library = \"/b\"\n");
    assert_eq!(fs::read_to_string(&other).unwrap(), "library = \"/a\"\n");
}
