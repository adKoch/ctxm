//! The config file's refusal when its staged path is taken: its own words, both paths escaped.

use super::*;

// catches: a taken staged path whose name breaks the one-line refusal (a newline or a quote
// printed raw), or the planted file removed.
#[test]
fn a_taken_staged_path_is_refused_on_one_line_with_both_paths_escaped() {
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path().join("odd\"\nname");
    fs::create_dir(&folder).unwrap();
    let file = folder.join("config.toml");
    fs::write(&file, "library = \"/a\"\n").unwrap();
    let staged = folder.join(format!("config.toml.{}.new", std::process::id()));
    fs::write(&staged, "planted\n").unwrap();

    let error = write_library(&file, Path::new("/b"))
        .unwrap_err()
        .to_string();

    let shown_folder = format!("{}/odd\\\"\\nname", directory.path().display());
    let expected = format!(
        "cannot write \"{shown_folder}/config.toml\": something is already at its staged path \
         \"{shown_folder}/config.toml.{}.new\", which was left as it was; the config file is \
         unchanged. Run the command again",
        std::process::id()
    );
    assert_eq!(error, expected);
    assert_eq!(fs::read_to_string(&staged).unwrap(), "planted\n");
    assert_eq!(fs::read_to_string(&file).unwrap(), "library = \"/a\"\n");
}
