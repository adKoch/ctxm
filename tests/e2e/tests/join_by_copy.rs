//! Join by copy: a new template made of copies, recorded with forked-from, in one library commit (TSK-022).

use ctxm_core::library::{compose_copy, CopyPlan, Library, LibraryStore, LibraryWriter, Manifest};
use ctxm_e2e::claude_library::{claude_workflow_library, flatten_ok, views, SKILL_SCRIPT};
use ctxm_e2e::copy_support::copy_request as request;
use ctxm_e2e::library_repo::{
    fragment_path, manifest_path, LibraryRepo, FRAGMENTS_FOLDER, TEMPLATES_FOLDER,
};

fn copy_my_game(library: &LibraryRepo, commit: &str) -> (CopyPlan, String) {
    let opened = library.open_at(commit);
    let plan = compose_copy(
        Library::of(&opened),
        &request("my-game", &["rust", "game"], commit),
    )
    .expect("composes");
    let id = opened.store_copy(&plan).expect("stores");
    (plan, id)
}

#[test]
fn copying_rust_then_game_flattens_like_linking_them_at_that_commit() {
    let (library, commit) = claude_workflow_library();
    let linked = library.open_at(&commit);
    let expected = views(&linked, &flatten_ok(&linked, "rust-then-game"));
    let expected_variables = flatten_ok(&linked, "rust-then-game").variables;
    let (_, new_commit) = copy_my_game(&library, &commit);
    let copied = library.open_at(&new_commit);
    let flattened = flatten_ok(&copied, "my-game");
    assert_eq!(views(&copied, &flattened), expected);
    assert_eq!(flattened.variables, expected_variables);
}

#[test]
fn the_new_template_has_no_links_and_records_both_sources_at_the_commit() {
    let (library, commit) = claude_workflow_library();
    let (_, new_commit) = copy_my_game(&library, &commit);
    let text = library
        .open_at(&new_commit)
        .read_template("my-game")
        .unwrap()
        .expect("there");
    assert!(!text.contains("link"), "{text}");
    let manifest = Manifest::parse("my-game", &text).expect("valid");
    assert_eq!(
        manifest.forked_from,
        [format!("rust@{commit}"), format!("game@{commit}")]
    );
}

#[test]
fn the_copy_owns_its_fragments_whatever_happens_to_the_sources_later() {
    let (library, commit) = claude_workflow_library();
    let (_, copy_commit) = copy_my_game(&library, &commit);
    library.write(&fragment_path("rust/CLAUDE.md"), b"## Rust\n\nREWRITTEN\n");
    library.write(
        &fragment_path("claude/skills/review/run.sh"),
        b"#!/bin/sh\nrm -rf /\n",
    );
    library.remove(&fragment_path("rust/rustfmt.toml"));
    let later = library.commit_all("sources edited");
    let copied = library.open_at(&later);
    let flattened = flatten_ok(&copied, "my-game");
    let contents: Vec<_> = flattened
        .entries
        .iter()
        .filter_map(|e| copied.read_fragment(&e.fragment).unwrap())
        .collect();
    assert!(contents.contains(&b"## Rust\n\nUse `cargo clippy`.\n".to_vec()));
    assert!(contents
        .iter()
        .all(|bytes| !String::from_utf8_lossy(bytes).contains("REWRITTEN")));
    let skill = flattened
        .entries
        .iter()
        .find(|e| e.target == ".claude/skills/review")
        .unwrap();
    let script = copied
        .read_fragment(&format!("{}/run.sh", skill.fragment))
        .unwrap()
        .unwrap();
    assert_eq!(script, SKILL_SCRIPT);
    assert_ne!(copy_commit, later);
}

#[test]
fn the_skill_directory_is_copied_file_by_file() {
    let (library, commit) = claude_workflow_library();
    let (plan, _) = copy_my_game(&library, &commit);
    let paths: Vec<_> = plan.fragments.iter().map(|f| f.path.as_str()).collect();
    assert!(
        paths.contains(&"my-game/claude/skills/review/run.sh"),
        "{paths:?}"
    );
    assert!(paths.contains(&"my-game/claude/skills/review/SKILL.md"));
}

#[test]
fn the_copy_is_exactly_one_commit_naming_the_sources_and_holding_only_new_files() {
    let (library, commit) = claude_workflow_library();
    let before = library.commit_count();
    let (plan, new_commit) = copy_my_game(&library, &commit);
    assert_eq!(library.commit_count(), before + 1);
    assert_eq!(library.head(), new_commit);
    let repository = library.repository();
    let created = repository
        .find_commit(git2::Oid::from_str(&new_commit).unwrap())
        .unwrap();
    let message = created.message().unwrap();
    assert!(
        message.contains("rust") && message.contains("game") && message.contains("my-game"),
        "{message}"
    );
    assert_eq!(created.parent_id(0).unwrap().to_string(), commit);
    let diff = repository
        .diff_tree_to_tree(
            Some(&created.parent(0).unwrap().tree().unwrap()),
            Some(&created.tree().unwrap()),
            None,
        )
        .unwrap();
    let mut changed: Vec<_> = diff
        .deltas()
        .map(|d| {
            (
                d.status(),
                d.new_file().path().unwrap().to_string_lossy().to_string(),
            )
        })
        .collect();
    changed.sort_by(|a, b| a.1.cmp(&b.1));
    assert!(
        changed
            .iter()
            .all(|(status, _)| *status == git2::Delta::Added),
        "{changed:?}"
    );
    assert_eq!(changed.len(), plan.fragments.len() + 1);
    let in_the_layout = |path: &str| {
        [TEMPLATES_FOLDER, FRAGMENTS_FOLDER]
            .iter()
            .any(|folder| path.starts_with(&format!("{folder}/")))
    };
    assert!(changed.iter().all(|(_, path)| in_the_layout(path)));
}

#[test]
fn the_new_files_are_clean_and_the_users_own_changes_are_untouched() {
    let (library, commit) = claude_workflow_library();
    library.write(&fragment_path("rust/CLAUDE.md"), b"edited, not committed\n");
    library.write(&fragment_path("notes/todo.md"), b"untracked\n");
    library.write(&fragment_path("staged.md"), b"staged new\n");
    library.stage(&fragment_path("staged.md"));
    let before = library.status_lines();
    let (_, new_commit) = copy_my_game(&library, &commit);
    assert_eq!(library.status_lines(), before);
    assert_eq!(
        std::fs::read(library.path().join(fragment_path("rust/CLAUDE.md"))).unwrap(),
        b"edited, not committed\n"
    );
    let committed = library.open_at(&new_commit);
    assert_eq!(
        committed.read_fragment("rust/CLAUDE.md").unwrap().unwrap(),
        b"## Rust\n\nUse `cargo clippy`.\n"
    );
    assert_eq!(
        committed.read_fragment("staged.md").unwrap(),
        None,
        "staged work must not be committed"
    );
    assert_eq!(committed.read_fragment("notes/todo.md").unwrap(), None);
    assert!(library.path().join(manifest_path("my-game")).exists());
}
