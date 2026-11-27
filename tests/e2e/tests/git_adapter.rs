//! The git adapter reads exactly what was committed at the pinned commit (TSK-012; ADR-005, ADR-009).

use ctxm_core::library::Library;
use ctxm_core::library::{flatten, LibraryStore};
use ctxm_e2e::claude_library::{claude_workflow_library, flatten_ok, views};
use ctxm_e2e::library_repo::LibraryRepo;
use ctxm_library_git::GitLibrary;

const CHANGED_RUST: &str = "[[entry]]\nfragment = \"rust/new.md\"\ntarget = \"NEW.md\"\n";

fn change_rust_after(library: &LibraryRepo) -> String {
    library.write(
        "local/templates/rust/template.toml",
        CHANGED_RUST.as_bytes(),
    );
    library.write("local/fragments/rust/CLAUDE.md", b"## Rust\n\nchanged\n");
    library.write("local/fragments/rust/new.md", b"new\n");
    library.commit_all("rust changed")
}

#[test]
fn a_template_is_read_as_it_was_at_the_pinned_commit() {
    let (library, first) = claude_workflow_library();
    let before = views(
        &library.open_at(&first),
        &flatten_ok(&library.open_at(&first), "rust"),
    );
    let second = change_rust_after(&library);
    let pinned = library.open_at(&first);
    assert_eq!(views(&pinned, &flatten_ok(&pinned, "rust")), before);
    assert_eq!(pinned.commit(), first);
    let current = library.open_at(&second);
    assert_eq!(flatten_ok(&current, "rust").entries.len(), 1);
    assert_eq!(
        current.read_fragment("rust/CLAUDE.md").unwrap().unwrap(),
        b"## Rust\n\nchanged\n"
    );
}

#[test]
fn an_abbreviated_commit_id_pins_the_same_commit_but_a_branch_name_does_not() {
    let (library, first) = claude_workflow_library();
    change_rust_after(&library);
    assert_eq!(library.open_at(&first[..10]).commit(), first);
    let branch = library
        .repository()
        .head()
        .unwrap()
        .shorthand()
        .unwrap()
        .to_string();
    for revision in [branch.as_str(), "HEAD", "HEAD~1", "main@{0}", ""] {
        assert!(
            GitLibrary::open_at(library.path(), revision).is_err(),
            "{revision:?} must not pin"
        );
    }
}

#[test]
fn the_working_tree_and_index_do_not_leak_in() {
    let (library, head) = claude_workflow_library();
    library.write(
        "local/fragments/rust/CLAUDE.md",
        b"## Rust\n\nUNCOMMITTED EDIT\n",
    );
    library.write(
        "local/templates/draft/template.toml",
        b"[[entry]]\nlink = \"rust\"\n",
    );
    library.write("local/fragments/untracked.md", b"secret\n");
    library.write("local/templates/rust/template.toml", b"# staged only\n");
    library.stage("local/templates/rust/template.toml");
    let opened = library.open();
    assert_eq!(opened.commit(), head);
    assert_eq!(
        opened.read_fragment("rust/CLAUDE.md").unwrap().unwrap(),
        b"## Rust\n\nUse `cargo clippy`.\n"
    );
    assert_eq!(opened.read_fragment("untracked.md").unwrap(), None);
    assert!(!opened.fragment_exists("untracked.md").unwrap());
    assert_eq!(opened.read_template("draft").unwrap(), None);
    assert_eq!(flatten_ok(&opened, "rust").entries.len(), 6);
    assert!(!opened
        .list_templates()
        .unwrap()
        .contains(&"draft".to_string()));
}

#[test]
fn templates_are_listed_sorted_including_nested_names() {
    let (library, _) = claude_workflow_library();
    library.write("local/templates/group/inner/template.toml", b"");
    library.write("local/templates/Zeta/template.toml", b"");
    library.write(
        "local/templates/not-a-template/readme.txt",
        b"no template.toml here",
    );
    library.commit_all("more");
    let names = library.open().list_templates().unwrap();
    assert_eq!(
        names,
        [
            "Zeta",
            "claude-base",
            "game",
            "group/inner",
            "rust",
            "rust-then-game"
        ]
    );
}

#[test]
fn only_names_that_could_be_flattened_and_printed_are_listed() {
    let library = LibraryRepo::init();
    library.write("local/templates/ok/template.toml", b"");
    library.write("local/templates/bad\u{1b}[31m/template.toml", b"");
    library.write("local/templates/line\nbreak/template.toml", b"");
    library.write("local/templates/rtl\u{202e}/template.toml", b"");
    library.write("local/templates/dots../template.toml", b"");
    library.commit_all("hostile names");
    assert_eq!(library.open().list_templates().unwrap(), ["ok"]);
}

#[test]
fn a_library_without_templates_lists_nothing() {
    let library = LibraryRepo::init();
    library.write("README.md", b"not a library yet\n");
    library.commit_all("readme");
    assert!(library.open().list_templates().unwrap().is_empty());
}

#[test]
fn symlinks_are_never_followed_out_of_the_library() {
    let (library, _) = claude_workflow_library();
    library.symlink("local/fragments/leak.md", "/etc/hostname");
    library.symlink("local/fragments/outside", "/etc");
    library.symlink(
        "local/templates/linked/template.toml",
        "../rust/template.toml",
    );
    library.commit_all("symlinks");
    let opened = library.open();
    assert!(
        opened.read_fragment("leak.md").is_err(),
        "a symlinked fragment is an error"
    );
    assert_eq!(opened.read_fragment("outside/hostname").unwrap(), None);
    assert!(opened.read_template("linked").is_err());
    assert!(!opened
        .list_templates()
        .unwrap()
        .contains(&"linked".to_string()));
    assert!(flatten(Library::of(&opened), "linked").is_err());
}

#[test]
fn fragment_bytes_are_exact_for_binary_and_crlf_and_directories_list_sorted() {
    let (library, _) = claude_workflow_library();
    let png: Vec<u8> = (0..=255u8).collect();
    library.write("local/fragments/logo.png", &png);
    library.commit_all("png");
    let opened = library.open();
    assert_eq!(opened.read_fragment("logo.png").unwrap().unwrap(), png);
    assert_eq!(
        opened.list_fragment_files("claude/skills/review").unwrap(),
        [
            "claude/skills/review/SKILL.md",
            "claude/skills/review/run.sh"
        ]
    );
    assert!(opened.fragment_exists("claude/skills/review").unwrap());
    assert_eq!(opened.read_fragment("claude/skills/review").unwrap(), None);
}
