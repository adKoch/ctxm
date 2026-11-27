//! What a copy carries over: merged variable defaults and awkward source names (TSK-022).

use ctxm_core::library::Library;
use ctxm_core::library::{compose_copy, flatten, LibraryStore, LibraryWriter, Manifest};
use ctxm_e2e::copy_support::copy_request as request;
use ctxm_e2e::library_repo::LibraryRepo;

#[test]
fn a_copy_of_two_sources_with_a_clashing_default_takes_the_later_one() {
    let library = LibraryRepo::init();
    library.write(
        "local/templates/a/template.toml",
        b"[variables]\nlang = \"a\"\nonly_a = \"1\"\n",
    );
    library.write(
        "local/templates/b/template.toml",
        b"[variables]\nlang = \"b\"\nonly_b = \"2\"\n",
    );
    let commit = library.commit_all("vars");
    let opened = library.open_at(&commit);
    let plan =
        compose_copy(Library::of(&opened), &request("ab", &["a", "b"], &commit)).expect("composes");
    library.open().store_copy(&plan).expect("stores");
    let flattened = flatten(Library::of(&library.open()), "ab").expect("flattens");
    assert_eq!(flattened.variables["lang"], "b");
    assert_eq!(flattened.variables["only_a"], "1");
    assert_eq!(flattened.variables["only_b"], "2");
    let reversed =
        compose_copy(Library::of(&opened), &request("ba", &["b", "a"], &commit)).expect("composes");
    assert!(
        reversed.manifest.contains("lang = \"a\""),
        "{}",
        reversed.manifest
    );
}

#[test]
fn a_source_name_full_of_toml_punctuation_stays_one_forked_from_entry() {
    let library = LibraryRepo::init();
    library.write("local/templates/we\"ird]name/template.toml", b"");
    library.write("local/templates/other/template.toml", b"");
    let commit = library.commit_all("weird");
    let opened = library.open_at(&commit);
    let plan = compose_copy(
        Library::of(&opened),
        &request("c", &["we\"ird]name", "other"], &commit),
    )
    .expect("composes");
    library.open().store_copy(&plan).expect("stores");
    let text = library.open().read_template("c").unwrap().unwrap();
    let manifest = Manifest::parse("c", &text).expect("still valid toml");
    assert_eq!(manifest.forked_from.len(), 2, "{text}");
    assert!(manifest.items.is_empty() || !text.contains("link"));
}

fn skill_template() -> &'static [u8] {
    b"[[entry]]\nfragment = \"skill\"\ntarget = \".claude/skills/skill\"\nmerge-type = \"replace\"\n"
}

#[test]
fn a_symlink_inside_a_skill_directory_is_never_followed_into_the_copy() {
    let library = LibraryRepo::init();
    library.write("local/templates/s/template.toml", skill_template());
    library.write("local/fragments/skill/SKILL.md", b"# skill\n");
    library.symlink("local/fragments/skill/secrets", "/etc/hostname");
    let commit = library.commit_all("skill with a symlink");
    let opened = library.open_at(&commit);
    let outcome = compose_copy(Library::of(&opened), &request("c", &["s"], &commit));
    if let Ok(plan) = outcome {
        let leaked = plan
            .fragments
            .iter()
            .any(|fragment| fragment.bytes == std::fs::read("/etc/hostname").unwrap());
        assert!(!leaked, "the symlink target was copied into the library");
    }
}

#[test]
fn a_skill_file_with_a_hostile_name_does_not_reach_the_library_unchecked() {
    let library = LibraryRepo::init();
    library.write("local/templates/s/template.toml", skill_template());
    library.write("local/fragments/skill/SKILL.md", b"# skill\n");
    library.write("local/fragments/skill/evil\n\u{1b}[31m.md", b"x");
    let commit = library.commit_all("skill with a hostile file name");
    let opened = library.open_at(&commit);
    if let Ok(plan) = compose_copy(Library::of(&opened), &request("c", &["s"], &commit)) {
        assert!(
            plan.fragments
                .iter()
                .all(|f| !f.path.contains('\n') && !f.path.contains('\u{1b}')),
            "{:?}",
            plan.fragments
        );
    }
}
