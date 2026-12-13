//! Reading and listing `local/presets/<name>.toml` through `GitLibrary`: committed trees only,
//! pinned commits read historical presets, and symlinks are refused (`apply-with-presets`,
//! `pin-template-to-commit`).

use ctxm_core::library::{Library, LibraryStore, Manifest, PresetScope, ReadFrom};

use super::builder::TestRepository;

// catches: `GitLibrary` leaking uncommitted/untracked presets from the working tree or missing
// committed presets under `local/presets/`.
#[test]
fn presets_are_read_and_listed_from_committed_tree_only() {
    let repository = TestRepository::from_fixtures();
    repository.write("local/presets/claude.toml", "[variables]\nagent = \"c\"\n");
    repository.write(
        "local/presets/antigravity.toml",
        "[variables]\nagent = \"a\"\n",
    );
    repository.write("local/presets/bad name.toml", "[variables]\nx = \"1\"\n");
    repository.commit_all("add presets");
    repository.write("local/presets/uncommitted.toml", "[variables]\nx = \"2\"\n");

    let library = repository.library();

    assert_eq!(
        library.list_presets().unwrap(),
        vec!["antigravity", "claude"]
    );
    assert!(library.read_preset("claude").unwrap().is_some());
    assert_eq!(library.read_preset("uncommitted").unwrap(), None);
}

// catches: pinned template reading `local/presets/<name>.toml` from HEAD instead of its pinned
// commit.
#[test]
fn pinned_commit_reads_older_preset_rather_than_head() {
    let repository = TestRepository::from_fixtures();
    repository.write(
        "local/templates/agent/template.toml",
        "[template]\nformat = 2\n",
    );
    repository.write(
        "local/presets/claude.toml",
        "[variables]\nagent_dir = \".v1\"\n",
    );
    let first = repository.commit_all("v1");
    repository.write(
        "local/presets/claude.toml",
        "[variables]\nagent_dir = \".v2\"\n",
    );
    repository.commit_all("v2");

    let git = repository.library();
    let manifest = Manifest::parse("agent", "[template]\nformat = 2\n").unwrap();
    let from = ReadFrom::Commit(first);
    let scope = PresetScope::of_manifest(Library::of(&git), &manifest, &from);
    let resolved = scope.resolve(&["claude".to_string()]).unwrap();

    assert_eq!(resolved.get("agent_dir").map(String::as_str), Some(".v1"));
}

// catches: symlinked `local/presets/<name>.toml` being followed or listed by `GitLibrary`.
#[cfg(unix)]
#[test]
fn symlinked_preset_file_is_refused_and_not_listed() {
    let repository = TestRepository::from_fixtures();
    repository.write("outside/secret.toml", "[variables]\nkey = \"leak\"\n");
    repository.symlink("local/presets/leak.toml", "../../outside/secret.toml");
    repository.write("local/presets/good.toml", "[variables]\nkey = \"ok\"\n");
    repository.commit_all("symlinked preset");

    let library = repository.library();

    let error = library.read_preset("leak").unwrap_err();
    assert!(error.0.contains("is a symlink"), "{}", error.0);
    assert_eq!(library.list_presets().unwrap(), vec!["good"]);
}

// catches: symlinked `local/presets` directory being followed by `read_preset` or `list_presets`.
#[cfg(unix)]
#[test]
fn symlinked_presets_directory_is_refused() {
    let repository = TestRepository::from_fixtures();
    repository.write("outside/claude.toml", "[variables]\nkey = \"leak\"\n");
    repository.symlink("local/presets", "../outside");
    repository.commit_all("symlinked presets dir");

    let library = repository.library();

    assert!(library
        .read_preset("claude")
        .unwrap_err()
        .0
        .contains("is a symlink"));
    assert!(library
        .list_presets()
        .unwrap_err()
        .0
        .contains("is a symlink"));
}
