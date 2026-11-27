//! A realistic Claude-workflow library: CLAUDE.md fragments (one with Windows line endings), a skill
//! directory with an executable script, settings TOML, a CI workflow full of `${{ }}`, and templates
//! that link each other so that `game` reaches `claude-base` twice (a diamond).

use ctxm_core::library::{flatten, FlatEntry, Flattened, Library, LibraryStore, ReleaseStore};
use ctxm_core::MergeType;

use crate::library_repo::LibraryRepo;

pub const CLAUDE_FRAGMENT: &[u8] =
    b"## Testing\r\n\r\nRun `{{ test_command }}` for {{ project.name }} ({{ lang }}).\r\n";
pub const RUST_FRAGMENT: &[u8] = b"## Rust\n\nUse `cargo clippy`.\n";
pub const SETTINGS_FRAGMENT: &[u8] = b"[permissions]\nallow = [\"Bash(cargo test)\"]\n";
pub const RUSTFMT_FRAGMENT: &[u8] = b"edition = \"2021\"\nmax_width = 100\n";
pub const GAME_RUSTFMT_FRAGMENT: &[u8] = b"max_width = 120\n";
pub const CI_FRAGMENT: &[u8] =
    b"on: push\njobs:\n  b:\n    steps:\n      - run: echo ${{ github.sha }} {% raw %}\n";
pub const SKILL_SCRIPT: &[u8] = b"#!/bin/sh\necho reviewing\n";

const CLAUDE_BASE: &str = r#"[template]
description = "Claude workflow"

[variables]
test_command = "make test"
lang = "none"

[[entry]]
fragment = "claude/CLAUDE.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
render = true

[[entry]]
fragment = "claude/settings.toml"
target = ".claude/settings.toml"
merge-type = "toml-merge"

[[entry]]
fragment = "claude/skills/review"
target = ".claude/skills/review"
merge-type = "replace"
"#;

const RUST: &str = r#"[variables]
test_command = "cargo test"
lang = "rust"

[[entry]]
link = "claude-base"

[[entry]]
fragment = "rust/CLAUDE.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "rust/rustfmt.toml"
target = "rustfmt.toml"
merge-type = "toml-merge"

[[entry]]
fragment = "rust/ci.yml"
target = ".github/workflows/ci.yml"
"#;

const GAME: &str = r#"[variables]
lang = "gdscript"

[[entry]]
link = "rust"

[[entry]]
link = "claude-base"

[[entry]]
fragment = "rust/rustfmt.toml"
target = "rustfmt.toml"
merge-type = "toml-override"

[[entry]]
fragment = "game/rustfmt.toml"
target = "rustfmt.toml"
merge-type = "toml-override"
"#;

const RUST_THEN_GAME: &str = "[[entry]]\nlink = \"rust\"\n\n[[entry]]\nlink = \"game\"\n";

/// Builds the library and commits it; returns the repository and the commit id.
pub fn claude_workflow_library() -> (LibraryRepo, String) {
    let library = LibraryRepo::init();
    library.write(
        "local/templates/claude-base/template.toml",
        CLAUDE_BASE.as_bytes(),
    );
    library.write("local/templates/rust/template.toml", RUST.as_bytes());
    library.write("local/templates/game/template.toml", GAME.as_bytes());
    library.write(
        "local/templates/rust-then-game/template.toml",
        RUST_THEN_GAME.as_bytes(),
    );
    library.write("local/fragments/claude/CLAUDE.md", CLAUDE_FRAGMENT);
    library.write("local/fragments/claude/settings.toml", SETTINGS_FRAGMENT);
    library.write_executable("local/fragments/claude/skills/review/run.sh", SKILL_SCRIPT);
    library.write(
        "local/fragments/claude/skills/review/SKILL.md",
        b"# Review\n",
    );
    library.write("local/fragments/rust/CLAUDE.md", RUST_FRAGMENT);
    library.write("local/fragments/rust/rustfmt.toml", RUSTFMT_FRAGMENT);
    library.write("local/fragments/rust/ci.yml", CI_FRAGMENT);
    library.write("local/fragments/game/rustfmt.toml", GAME_RUSTFMT_FRAGMENT);
    let commit = library.commit_all("initial library");
    (library, commit)
}

/// What an entry does, independent of where its fragment is stored and which template it came from.
#[derive(Debug, PartialEq, Eq)]
pub struct EntryView {
    pub target: String,
    pub merge_type: Option<MergeType>,
    pub render: bool,
    pub content: Option<Vec<u8>>,
}

pub fn views(store: &dyn LibraryStore, flattened: &Flattened) -> Vec<EntryView> {
    flattened
        .entries
        .iter()
        .map(|entry| view(store, entry))
        .collect()
}

fn view(store: &dyn LibraryStore, entry: &FlatEntry) -> EntryView {
    EntryView {
        target: entry.target.clone(),
        merge_type: entry.merge_type,
        render: entry.render,
        content: store.read_fragment(&entry.fragment).expect("readable"),
    }
}

pub fn flatten_ok<Adapter: LibraryStore + ReleaseStore>(store: &Adapter, name: &str) -> Flattened {
    flatten(Library::of(store), name).unwrap_or_else(|error| panic!("{name} flattens: {error}"))
}
