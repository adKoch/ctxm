//! `setTemplateDescription` (REQ-003 §2.3): a local template's description read at a commit is
//! saved as one library commit; a save with an older commit, for a name that is no local template,
//! over uncommitted changes or with a text that is no description is refused with its reason, and
//! nothing is written. A name the library cannot store is invalid on `getTemplate` and `previewTemplate` too.

use std::fs;

use ctxm_core::library::Manifest;
use ctxm_e2e::apply_sandbox::{snapshot_of, ApplySandbox};
use ctxm_e2e::server_sandbox::{encoded, Reply, Served};

const RUST: &str = "# Shared rules\n[template]\ndescription = \"Rust projects\"\n\n[[entry]]\nfragment = \"rust/CLAUDE.md\"\ntarget = \"CLAUDE.md\"\n";
const RUST_TOML: &str = "local/templates/rust/template.toml";

fn library() -> (ApplySandbox, Served) {
    let sandbox = ApplySandbox::empty();
    sandbox.template("rust", RUST);
    sandbox.template("inline", "template = {}\n");
    sandbox.fragment("rust/CLAUDE.md", b"# Rust\n");
    sandbox.commit();
    let server = Served::start(&sandbox);
    (sandbox, server)
}

fn save(server: &Served, name: &str, read_at: &str) -> Reply {
    let body = format!(
        r##"{{"name":{name:?},"readAt":{read_at:?},"description":"# Rust\n\nFor *every* crate."}}"##
    );
    server.post("/templates/description", &body)
}

fn read_template(sandbox: &ApplySandbox) -> String {
    fs::read_to_string(sandbox.library.path().join(RUST_TOML)).expect("the template")
}

#[test]
fn a_description_read_at_the_current_commit_is_saved_as_one_commit() {
    let (sandbox, server) = library();
    let commits = sandbox.library.commit_count();
    let reply = save(&server, "rust", &sandbox.library.head());
    assert_eq!(reply.status, 200, "{}", reply.text());
    assert_eq!(sandbox.library.commit_count(), commits + 1);
    let head = sandbox.library.head();
    assert!(
        reply.text().contains(&format!(r#""commit":"{head}""#)),
        "{}",
        reply.text()
    );
    let saved = read_template(&sandbox);
    let manifest = Manifest::parse("rust", &saved).expect("a template");
    let description = manifest.description.as_deref();
    assert_eq!(description, Some("# Rust\n\nFor *every* crate."), "{saved}");
    assert!(saved.starts_with("# Shared rules\n[template]\n"), "{saved}");
    assert_eq!(sandbox.library.status_lines(), Vec::<String>::new());
}

#[test]
fn the_template_answer_names_the_commit_it_was_read_at() {
    let (sandbox, server) = library();
    let reply = server.get("/templates/detail?name=rust");
    let commit = format!(r#""commit":"{}""#, sandbox.library.head());
    assert!(reply.text().contains(&commit), "{}", reply.text());
}

#[test]
fn a_save_read_at_an_older_commit_is_refused_as_library_changed() {
    let (sandbox, server) = library();
    let older = sandbox.library.head();
    sandbox.fragment("rust/CLAUDE.md", b"# Rust, changed\n");
    sandbox.commit();
    let before = snapshot_of(sandbox.library.path());
    assert_refused(&save(&server, "rust", &older), 409, "library-changed");
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}

#[test]
fn a_name_that_is_no_local_template_is_not_found() {
    let (sandbox, server) = library();
    let before = snapshot_of(sandbox.library.path());
    for name in ["nothing", "subscribed/rust"] {
        let reply = save(&server, name, &sandbox.library.head());
        assert_refused(&reply, 404, "template-not-found");
    }
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}

#[test]
fn a_malformed_name_is_an_invalid_name_as_on_compose() {
    let (sandbox, server) = library();
    let before = snapshot_of(sandbox.library.path());
    for name in ["../rust", "rust/.git", "rust/", ""] {
        let reply = save(&server, name, &sandbox.library.head());
        assert_refused(&reply, 400, "invalid-name");
    }
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}

#[test]
fn a_name_with_a_git_segment_is_an_invalid_name_on_a_read_or_preview_as_on_a_save() {
    let (sandbox, server) = library();
    let before = snapshot_of(sandbox.library.path());
    for read in ["/templates/detail", "/templates/preview"] {
        for name in ["rust/.git", ".GIT/x"] {
            let reply = server.get(&format!("{read}?name={}", encoded(name)));
            assert_refused(&reply, 400, "invalid-name");
        }
    }
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}

#[test]
fn a_template_toml_with_uncommitted_changes_is_refused_and_kept() {
    let (sandbox, server) = library();
    let edited = format!("{RUST}# mine\n");
    sandbox.template("rust", &edited);
    let reply = save(&server, "rust", &sandbox.library.head());
    assert_refused(&reply, 409, "unsaved-changes");
    assert_eq!(read_template(&sandbox), edited);
}

#[test]
fn a_description_that_is_no_text_is_a_bad_request() {
    let (sandbox, server) = library();
    let before = snapshot_of(sandbox.library.path());
    let head = sandbox.library.head();
    for description in ["42", "null", r#"["a"]"#, r#""\ud800""#] {
        let body = format!(r#"{{"name":"rust","readAt":"{head}","description":{description}}}"#);
        let reply = server.post("/templates/description", &body);
        assert_refused(&reply, 400, "bad-request");
    }
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}

#[test]
fn a_template_whose_description_has_no_place_is_refused_as_a_library_error() {
    let (sandbox, server) = library();
    let before = snapshot_of(sandbox.library.path());
    let reply = save(&server, "inline", &sandbox.library.head());
    assert_refused(&reply, 422, "library-error");
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}

fn assert_refused(reply: &Reply, status: u16, word: &str) {
    let text = reply.text();
    assert_eq!(reply.status, status, "{text}");
    assert!(text.contains(&format!(r#""error":"{word}""#)), "{text}");
}
