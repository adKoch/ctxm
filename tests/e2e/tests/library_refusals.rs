//! A broken or unsafe template is refused before anything is written, with an error that names it (TSK-010, TSK-023, ADR-008).

use ctxm_core::library::flatten;
use ctxm_core::library::Library;
use ctxm_e2e::claude_library::claude_workflow_library;
use ctxm_e2e::library_repo::LibraryRepo;

fn library_with_template(name: &str, toml: &str) -> LibraryRepo {
    let library = LibraryRepo::init();
    library.write(
        &format!("local/templates/{name}/template.toml"),
        toml.as_bytes(),
    );
    library.write("local/fragments/f.md", b"x\n");
    library.commit_all("t");
    library
}

fn error_of(toml: &str) -> String {
    let library = library_with_template("t", toml);
    flatten(Library::of(&library.open()), "t")
        .expect_err("refused")
        .to_string()
}

#[test]
fn a_missing_fragment_unknown_merge_type_and_unsafe_targets_are_refused_naming_template_and_entry()
{
    let missing = error_of("[[entry]]\nfragment = \"nope.md\"\ntarget = \"A.md\"\n");
    assert!(
        missing.contains("`t`") && missing.contains("nope.md"),
        "{missing}"
    );
    let unknown = error_of(
        "[[entry]]\nfragment = \"f.md\"\ntarget = \"A.md\"\nmerge-type = \"markdown-mrege\"\n",
    );
    assert!(
        unknown.contains("`t`") && unknown.contains("markdown-mrege"),
        "{unknown}"
    );
    for target in [
        "/etc/cron.d/x",
        "../escape.md",
        "a/../../b",
        "C:evil",
        "a\\\\b",
        "dir/",
        "",
    ] {
        let toml = format!("[[entry]]\nfragment = \"f.md\"\ntarget = \"{target}\"\n");
        let message = error_of(&toml);
        assert!(
            message.contains("`t`") && message.contains("target"),
            "{target:?}: {message}"
        );
    }
}

#[test]
fn hostile_names_cannot_forge_lines_or_escape_sequences_in_an_error() {
    for target in [
        "a\\u001b[31mred",
        "a\\nERROR: forged",
        "a\\u202eb",
        "a\\u2028b",
        "a\\u200bb",
        "a\\u0000b",
    ] {
        let toml = format!("[[entry]]\nfragment = \"f.md\"\ntarget = \"{target}\"\n");
        let message = error_of(&toml);
        assert!(
            !message
                .chars()
                .any(|c| c.is_control() && c != '\n' || "\u{202e}\u{2028}\u{200b}".contains(c)),
            "{message:?}"
        );
        assert!(!message.contains("\nERROR"), "{message:?}");
    }
}

#[test]
fn a_raw_escape_byte_in_a_broken_template_toml_does_not_reach_the_message() {
    let message = error_of("[[entry]\nfragment = \"\u{1b}[31m\"\n");
    assert!(!message.contains('\u{1b}'), "{message:?}");
    assert!(message.contains("`t`"));
}

#[test]
fn unknown_keys_and_incomplete_entries_are_refused() {
    assert!(error_of("[[entry]]\nfragmnt = \"f.md\"\ntarget = \"A.md\"\n").contains("`t`"));
    assert!(error_of("[[entry]]\nfragment = \"f.md\"\n").contains("`t`"));
    assert!(error_of("[[entry]]\nlink = \"x\"\ntarget = \"A.md\"\n").contains("`t`"));
    let twice = "[[entry]]\nfragment = \"f.md\"\ntarget = \"A.md\"\n[[entry]]\nfragment = \"f.md\"\ntarget = \"A.md\"\n";
    assert!(error_of(twice).contains("twice"));
}

#[test]
fn variable_names_a_fragment_cannot_reach_are_refused_with_the_name_escaped() {
    for name in [
        "true", "false", "none", "True", "False", "None", "not", "project", "has-dash", "1x", "a b",
    ] {
        let message = error_of(&format!("[variables]\n\"{name}\" = \"v\"\n"));
        assert!(
            message.contains("`t`") && message.contains(&format!("`{name}`")),
            "{name}: {message}"
        );
        assert!(message.contains("refused"), "{message}");
    }
    let hostile = error_of("[variables]\n\"x\\u001b[31m\" = \"v\"\n");
    assert!(!hostile.contains('\u{1b}'), "{hostile:?}");
}

#[test]
fn an_unknown_link_and_an_unknown_root_template_are_named() {
    let (library, _) = claude_workflow_library();
    let error = flatten(Library::of(&library.open()), "no-such")
        .expect_err("unknown")
        .to_string();
    assert!(error.contains("no-such"), "{error}");
    let linking = library_with_template("t", "[[entry]]\nlink = \"ghost\"\n");
    let linked = flatten(Library::of(&linking.open()), "t")
        .expect_err("unknown link")
        .to_string();
    assert!(
        linked.contains("`t`") && linked.contains("ghost"),
        "{linked}"
    );
}
