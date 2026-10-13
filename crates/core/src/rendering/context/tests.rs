use std::path::Path;

use super::ProjectBuiltins;

#[test]
fn a_folder_gives_its_path_and_its_last_segment_as_the_name() {
    let builtins = ProjectBuiltins::of_folder(Path::new("/work/my game"));

    assert_eq!(builtins.name, "my game");
    assert_eq!(builtins.path, "/work/my game");
}

#[test]
fn the_root_folder_has_an_empty_name() {
    let builtins = ProjectBuiltins::of_folder(Path::new("/"));

    assert_eq!(builtins.name, "");
    assert_eq!(builtins.path, "/");
}
