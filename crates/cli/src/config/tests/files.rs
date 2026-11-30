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

/// Whether the user running the tests ignores file modes, as root does.
fn may_write_a_read_only_file() -> bool {
    let (_directory, file) = write_raw("");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o444)).unwrap();
    fs::OpenOptions::new().write(true).open(&file).is_ok()
}

// catches: a read-only config replaced by the rename, where 0.7's write refused it. Under root
// nothing is refused, so the test returns early and checks nothing; its note shows only with
// `-- --nocapture`.
#[test]
fn a_read_only_config_is_refused_and_left_as_it_was() {
    if may_write_a_read_only_file() {
        eprintln!("skipped: this user may write a read-only file (root), so none is refused");
        return;
    }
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

// catches: a loop of links replaced by a file, or a link retargeted or a staged file left after
// the refusal (the kernel ends the loop itself, so this cannot catch a missing bound in
// `content_path`).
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
    assert_eq!(fs::read_link(&link).unwrap(), Path::new("other.toml"));
    let other = link.with_file_name("other.toml");
    assert_eq!(fs::read_link(other).unwrap(), Path::new("config.toml"));
}

/// `count` relative links beside `real`, each to the one before and the first to `real`: the
/// last one, which a write starts from, by the folder's real path (the kernel counts a linked
/// folder above it too), and the names in the folder, sorted.
fn chain_of_links(real: &Path, count: usize) -> (PathBuf, Vec<String>) {
    let real = fs::canonicalize(real).unwrap();
    let mut names = vec![real.file_name().unwrap().to_string_lossy().into_owned()];
    for number in 1..=count {
        let name = format!("link-{number:02}.toml");
        symlink(names.last().unwrap(), real.with_file_name(&name)).unwrap();
        names.push(name);
    }
    let last = real.with_file_name(names.last().unwrap());
    names.sort();
    (last, names)
}

// catches: a chain of exactly 40 links refused as too many, where Linux, and the docs, follow 40.
#[test]
fn a_write_through_a_chain_of_forty_links_replaces_the_file_at_its_end() {
    let (_directory, real) = write_raw("library = \"/a\"\n");
    let (last, names) = chain_of_links(&real, 40);
    write_library(&last, Path::new("/b")).unwrap();
    assert!(is_link(&last));
    assert_eq!(fs::read_to_string(&real).unwrap(), "library = \"/b\"\n");
    assert_eq!(names_beside(&real), names);
}

// catches: the kernel's refusal of a 41-link chain (it refuses before `content_path`'s own bound)
// printed on more than one line, or the file or a link changed after it.
#[test]
fn a_chain_of_forty_one_links_is_refused_and_kept() {
    let (_directory, real) = write_raw("library = \"/a\"\n");
    let (last, names) = chain_of_links(&real, 41);
    let error = write_library(&last, Path::new("/b"))
        .unwrap_err()
        .to_string();
    assert!(!error.contains('\n'), "{error}");
    assert!(is_link(&last));
    assert_eq!(fs::read_to_string(&real).unwrap(), "library = \"/a\"\n");
    assert_eq!(names_beside(&real), names);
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
    assert_eq!(names_beside(&file), ["config.toml", "other.toml"]);
}
