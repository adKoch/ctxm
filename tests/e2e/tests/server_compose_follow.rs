//! `composeTemplate` with a follow flag per source and a description (REQ-003 §2.5, ADR-017): the
//! template is stored as the core composes it, in one library commit, and a clash between a
//! copied and a followed source is refused naming it, with nothing written.

use ctxm_core::library::Manifest;
use ctxm_e2e::apply_sandbox::{snapshot_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::stdout_of;
use ctxm_e2e::library_repo::manifest_path;
use ctxm_e2e::server_sandbox::{Reply, Served};

const BASE: &str = "[variables]\nlang = \"rust\"\n\n[[entry]]\nfragment = \"base/CLAUDE.md\"\ntarget = \"CLAUDE.md\"\n";
const ART: &str = "[[entry]]\nfragment = \"art/NOTES.md\"\ntarget = \"NOTES.md\"\n";
const SAME_VARIABLE: &str = "[variables]\nlang = \"go\"\n";
const SAME_ENTRY: &str = "[[entry]]\nfragment = \"base/CLAUDE.md\"\ntarget = \"CLAUDE.md\"\n";

/// `base` (a variable and an entry), `art` (an entry of its own) and two templates that clash
/// with `base`: one sets its variable, one uses its fragment for its target.
fn library() -> (ApplySandbox, Served) {
    let sandbox = ApplySandbox::empty();
    sandbox.template("base", BASE);
    sandbox.template("art", ART);
    sandbox.template("same-variable", SAME_VARIABLE);
    sandbox.template("same-entry", SAME_ENTRY);
    sandbox.fragment("base/CLAUDE.md", b"# Base\n");
    sandbox.fragment("art/NOTES.md", b"# Art\n");
    sandbox.commit();
    let server = Served::start(&sandbox);
    (sandbox, server)
}

fn compose(server: &Served, sources: &str) -> Reply {
    let body =
        format!(r##"{{"name":"game","sources":{sources},"description":"# Game\nFollows base."}}"##);
    server.post("/templates/compose", &body)
}

#[test]
fn a_followed_and_a_copied_source_are_stored_in_order_as_one_commit() {
    let (sandbox, server) = library();
    let (commits, read_at) = (sandbox.library.commit_count(), sandbox.library.head());
    let reply = compose(
        &server,
        r#"[{"template":"base","follow":true},{"template":"art","follow":false}]"#,
    );
    assert_eq!(reply.status, 201, "{}", reply.text());
    assert_eq!(sandbox.library.commit_count(), commits + 1);
    let stored = std::fs::read_to_string(sandbox.library.path().join(manifest_path("game")))
        .expect("stored");
    let link = stored
        .find("link = \"base\"")
        .expect("base is followed by link");
    let copy = stored.find("game/art/NOTES.md").expect("art is copied");
    assert!(link < copy, "the sources keep their order:\n{stored}");
    assert!(stored.contains(&format!("art@{read_at}")), "{stored}");
    assert!(
        !stored.contains("base@"),
        "a followed source is not forked from"
    );
    let manifest = Manifest::parse("game", &stored).expect("a template");
    assert_eq!(
        manifest.description.as_deref(),
        Some("# Game\nFollows base.")
    );
}

#[test]
fn the_answer_says_what_was_stored() {
    let (sandbox, server) = library();
    let reply = compose(
        &server,
        r#"[{"template":"base","follow":true},{"template":"art","follow":false}]"#,
    );
    let text = reply.text();
    assert!(
        text.contains(&format!(r#""commit":"{}""#, sandbox.library.head())),
        "{text}"
    );
    let sources = r#""sources":[{"template":{"raw":"base","shown":"base"},"follow":true},{"template":{"raw":"art","shown":"art"},"follow":false}]"#;
    assert!(text.contains(sources), "{text}");
    assert!(
        text.contains(r##""raw":"# Game\nFollows base.""##),
        "{text}"
    );
}

#[test]
fn the_cli_shows_the_composed_template_with_both_sources_entries() {
    let (sandbox, server) = library();
    compose(
        &server,
        r#"[{"template":"base","follow":true},{"template":"art","follow":false}]"#,
    );
    let shown = stdout_of(&sandbox.run(&["--porcelain", "show", "game"]));
    assert!(shown.contains("base/CLAUDE.md"), "{shown}");
    assert!(shown.contains("game/art/NOTES.md"), "{shown}");
}

#[test]
fn a_variable_set_by_a_copied_and_a_followed_source_is_refused_naming_it() {
    let (sandbox, server) = library();
    let before = snapshot_of(sandbox.library.path());
    let reply = compose(
        &server,
        r#"[{"template":"base","follow":true},{"template":"same-variable","follow":false}]"#,
    );
    assert_refused(&reply, 409, "variable-clash");
    assert!(reply.text().contains("`lang`"), "{}", reply.text());
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}

#[test]
fn a_fragment_and_target_used_by_a_copied_and_a_followed_source_is_refused_naming_it() {
    let (sandbox, server) = library();
    let before = snapshot_of(sandbox.library.path());
    let reply = compose(
        &server,
        r#"[{"template":"same-entry","follow":false},{"template":"base","follow":true}]"#,
    );
    assert_refused(&reply, 409, "entry-clash");
    assert!(
        reply.text().contains("`base/CLAUDE.md`"),
        "{}",
        reply.text()
    );
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}

#[test]
fn the_old_single_join_choice_is_a_bad_request() {
    let (sandbox, server) = library();
    let before = snapshot_of(sandbox.library.path());
    let reply = server.post(
        "/templates/compose",
        r#"{"name":"game","join":"link","sources":["base"]}"#,
    );
    assert_refused(&reply, 400, "bad-request");
    assert!(reply.text().contains("join"), "{}", reply.text());
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}

fn assert_refused(reply: &Reply, status: u16, word: &str) {
    let text = reply.text();
    assert_eq!(reply.status, status, "{text}");
    assert!(text.contains(&format!(r#""error":"{word}""#)), "{text}");
}
