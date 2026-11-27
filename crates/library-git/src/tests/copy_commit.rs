//! Join by copy written to the git library (TSK-022): one commit, the user's work untouched.

use ctxm_core::library::Library;
use ctxm_core::library::{
    compose_copy, flatten, CopyPlan, CopyRequest, LibraryStore, LibraryWriter, Manifest,
};

use super::builder::TestRepository;
use crate::GitLibrary;

pub fn plan_for(library: &GitLibrary, name: &str, sources: &[&str]) -> CopyPlan {
    let request = CopyRequest {
        name: name.to_string(),
        sources: sources.iter().map(|source| source.to_string()).collect(),
        commit: library.commit(),
    };
    compose_copy(Library::of(library), &request).expect("compose copy")
}

pub fn copy(repository: &TestRepository, name: &str, sources: &[&str]) -> String {
    let library = repository.library();
    let plan = plan_for(&library, name, sources);
    library.store_copy(&plan).expect("store copy")
}

#[test]
fn a_copy_is_one_commit_holding_the_template_and_its_fragments() {
    let repository = TestRepository::from_fixtures();
    let before = repository.head_id();

    let commit = copy(&repository, "my-game", &["rust", "game"]);

    assert_eq!(repository.commit_count(), 2);
    assert_eq!(repository.head_id(), commit);
    let (parents, message) = repository.commit_details(&commit);
    assert_eq!(parents, std::slice::from_ref(&before));
    assert!(message.contains("rust, game") && message.contains("my-game"));
    let copied = repository.library_at(&commit);
    let text = copied.read_template("my-game").unwrap().unwrap();
    let manifest = Manifest::parse("my-game", &text).unwrap();
    assert_eq!(
        manifest.forked_from,
        [format!("rust@{before}"), format!("game@{before}")]
    );
    assert!(flatten(Library::of(&copied), "my-game").is_ok());
}

#[test]
fn the_copy_is_checked_out_and_clean() {
    let repository = TestRepository::from_fixtures();

    copy(&repository, "my-game", &["rust"]);

    assert!(repository.status().is_empty(), "{:?}", repository.status());
    let files = repository.working_files();
    assert!(files.contains(&"local/templates/my-game/template.toml".to_string()));
    assert!(files.contains(&"local/fragments/my-game/rust/rustfmt.toml".to_string()));
}

#[test]
fn the_copy_keeps_the_original_bytes_when_the_source_changes_later() {
    let repository = TestRepository::from_fixtures();
    let original = repository
        .library()
        .read_fragment("rust/rustfmt.toml")
        .unwrap();
    let commit = copy(&repository, "my-game", &["rust"]);
    repository.write("local/fragments/rust/rustfmt.toml", "changed");
    let later = repository.commit_all("change the source");

    let copied = repository.library_at(&later);

    let owned = copied.read_fragment("my-game/rust/rustfmt.toml").unwrap();
    assert_eq!(owned, original);
    assert_ne!(copied.read_fragment("rust/rustfmt.toml").unwrap(), original);
    assert_ne!(commit, later);
}

#[test]
fn the_users_uncommitted_changes_are_left_alone() {
    let repository = TestRepository::from_fixtures();
    repository.write("local/fragments/rust/rustfmt.toml", "edited, not committed");
    repository.write("notes/todo.txt", "untracked");
    repository.write("staged.txt", "staged");
    repository.stage("staged.txt");
    let status_before = repository.status();

    copy(&repository, "my-game", &["game"]);

    assert_eq!(repository.status(), status_before);
    assert_eq!(
        repository.read("local/fragments/rust/rustfmt.toml"),
        "edited, not committed"
    );
    assert_eq!(repository.read("notes/todo.txt"), "untracked");
}

#[test]
fn a_directory_fragment_is_copied_with_all_its_files() {
    let repository = TestRepository::from_fixtures();
    let entry = "[[entry]]\nfragment = \"skill\"\ntarget = \".claude/skill\"\n";
    repository.write("local/templates/skills/template.toml", entry);
    repository.write("local/fragments/skill/SKILL.md", "one");
    repository.write("local/fragments/skill/deep/more.md", "two");
    repository.commit_all("a skill");

    let commit = copy(&repository, "mine", &["skills"]);

    let copied = repository.library_at(&commit);
    let files = copied.list_fragment_files("mine/skill").unwrap();
    assert_eq!(files, ["mine/skill/SKILL.md", "mine/skill/deep/more.md"]);
    assert_eq!(
        copied.read_fragment("mine/skill/deep/more.md").unwrap(),
        Some(b"two".to_vec())
    );
}

#[test]
fn a_bare_library_gets_the_commit_without_a_working_tree() {
    let source = TestRepository::from_fixtures();
    let bare = tempfile::TempDir::new().unwrap();
    let url = source.path().to_str().unwrap();
    git2::build::RepoBuilder::new()
        .bare(true)
        .clone(url, bare.path())
        .unwrap();
    let library = GitLibrary::open(bare.path()).unwrap();
    let plan = plan_for(&library, "my-game", &["rust"]);

    let commit = library.store_copy(&plan).unwrap();

    let reopened = GitLibrary::open_at(bare.path(), &commit).unwrap();
    assert!(reopened.read_template("my-game").unwrap().is_some());
}
