//! Tester's milestone 3 probes for release 0.7 (REQ-009 §2.4, §2a.4, §2a.7): the API's draft
//! preview against `ctxm draft show`, a denylisted file withheld, the "kept as it is; no longer
//! managed" words and the escaping of content as `ctxm diff` prints it.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::server_sandbox::{encoded, Served};

const GAME: &str =
    "[[entry]]\nfragment = \"game.md\"\ntarget = \"CLAUDE.md\"\nmerge-type = \"markdown-merge\"\n";
const NIX: &str = "[[entry]]\nfragment = \"nix.md\"\ntarget = \"CLAUDE.md\"\nmerge-type = \"markdown-merge\"\n\n[[entry]]\nfragment = \"flake.nix\"\ntarget = \"flake.nix\"\nmerge-type = \"replace\"\n";
const KEPT: &str = "kept as it is; no longer managed";

fn ok(s: &ApplySandbox, args: &[&str]) -> String {
    let o = s.run(args);
    assert_eq!(
        exit_code(&o),
        0,
        "{args:?}: {}{}",
        stderr_of(&o),
        stdout_of(&o)
    );
    stdout_of(&o)
}

fn applied(s: &ApplySandbox, cmd: &[&str]) {
    let id = identifier_of(&s.run(&[cmd, &["--dry-run"]].concat()));
    ok(s, &[cmd, &["--yes", &id]].concat());
}

/// [game-code, nix] applied, owner edit of flake.nix, own fragment with quotes, backslash, tab;
/// draft removes nix and adds the fragment; library moved after the draft.
fn project() -> ApplySandbox {
    let s = ApplySandbox::empty();
    s.template("game-code", GAME);
    s.template("nix", NIX);
    s.fragment("game.md", b"# Game\n\nGame rules.\n");
    s.fragment("nix.md", b"# Nix\n\nUse nix.\n");
    s.fragment("flake.nix", b"{ }\n");
    s.commit();
    applied(&s, &["apply", "game-code"]);
    applied(&s, &["apply", "nix"]);
    s.project_file("flake.nix", b"{ edited = true; }\n");
    s.project_file("mine.md", b"# Mine\n\nSay \"hi\" \\ there\tTabbed.\n");
    ok(&s, &["draft", "remove", "nix"]);
    ok(
        &s,
        &["draft", "add-file", "mine.md", "--target", "CLAUDE.md"],
    );
    s.fragment("game.md", b"# Game\n\nGame rules v2.\n");
    s.commit();
    s
}

#[test]
fn words_and_escaping_in_draft_show_and_apply_review() {
    let s = project();
    let list = ok(&s, &["draft", "show"]);
    assert!(list.contains("flake.nix") && list.contains(KEPT), "{list}");
    let file = ok(&s, &["draft", "show", "CLAUDE.md"]);
    eprintln!("{file}");
    assert!(file.contains("\\u{9}"), "tab escaped: {file}");
    assert!(file.contains("\"hi\" \\ there"), "{file}");
    assert!(!file.contains('\t'), "raw tab: {file:?}");
    let review = stdout_of(&s.run(&["apply", "--dry-run"]));
    assert!(review.contains(KEPT), "{review}");
    let por = ok(&s, &["--porcelain", "draft", "show"]);
    assert!(por.contains("no-longer-managed"), "{por}");
}

#[test]
fn api_preview_equals_draft_show() {
    let s = project();
    let served = Served::start(&s);
    let path = s.project().to_string_lossy().into_owned();
    let r = served.get(&format!("/projects/draft?project={}", encoded(&path)));
    let body = r.text();
    eprintln!("{} {body}", r.status);
    assert_eq!(r.status, 200);
    assert!(body.contains("\"libraryChanged\":true"), "{body}");
    let por = ok(&s, &["--porcelain", "draft", "show"]);
    eprintln!("{por}");
    let plan = por.lines().find(|l| l.starts_with("draft")).unwrap();
    let id = plan
        .split('\t')
        .find(|f| f.len() >= 8 && f.chars().all(|c| c.is_ascii_hexdigit()))
        .unwrap_or("");
    assert!(
        !id.is_empty() && body.contains(id),
        "plan id {id} in {body}"
    );
    // flake.nix is no longer managed; CLAUDE.md lines have sources
    let flake = &body[body.find("\"flake.nix\"").unwrap()..];
    assert!(
        flake[..flake
            .find("\"path\"")
            .map_or(flake.len().min(600), |i| i.max(1))]
            .contains("\"managed\":false")
            || flake.contains("\"managed\":false"),
        "{flake}"
    );
    assert!(
        body.contains("\"own\"") && body.contains("\"template\""),
        "{body}"
    );
    // refusals
    let none = served.get(&format!(
        "/projects/draft?project={}",
        encoded("/nonexistent/x")
    ));
    assert_eq!(none.status, 404, "{}", none.text());
}

#[test]
fn no_draft_is_refused_and_denylisted_content_withheld() {
    let s = ApplySandbox::empty();
    s.template("game-code", GAME);
    s.fragment("game.md", b"# Game\n");
    s.commit();
    applied(&s, &["apply", "game-code"]);
    let served = Served::start(&s);
    let path = s.project().to_string_lossy().into_owned();
    let r = served.get(&format!("/projects/draft?project={}", encoded(&path)));
    assert_eq!(r.status, 409, "{}", r.text());
    assert!(r.text().contains("no-draft"));
    // denylisted: a draft writing .env
    s.project_file("secret.txt", b"TOPSECRET-VALUE\n");
    ok(&s, &["draft", "add-file", "secret.txt", "--target", ".env"]);
    let r = served.get(&format!("/projects/draft?project={}", encoded(&path)));
    eprintln!("{}", r.text());
    assert_eq!(r.status, 200);
    assert!(!r.text().contains("TOPSECRET-VALUE"), "{}", r.text());
    let shown = ok(&s, &["draft", "show"]);
    assert!(!shown.contains("TOPSECRET-VALUE"), "{shown}");
}

/// Manual probe: serves the project of the scenario until `$CTXM_PROBE_STOP` exists; the address
/// goes to `$CTXM_PROBE_ADDR`. Run with `--ignored`.
#[test]
#[ignore]
fn serve_for_a_browser() {
    let s = project();
    let served = Served::start(&s);
    let addr = std::env::var("CTXM_PROBE_ADDR").unwrap();
    let stop = std::env::var("CTXM_PROBE_STOP").unwrap();
    std::fs::write(
        &addr,
        format!("{}\n{}\n", served.address(), s.project().display()),
    )
    .unwrap();
    while !std::path::Path::new(&stop).exists() {
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
}
