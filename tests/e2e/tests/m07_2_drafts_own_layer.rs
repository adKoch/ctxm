//! Tester's milestone 2 probes for release 0.7 (REQ-009 §2.3-§2.6, §2a.1-§2a.3, §2a.7-§2a.8, §6):
//! a draft apply against `draft show --out`, the own layer through an update, and nothing of the
//! owner's text lost when templates are taken out.

use ctxm_e2e::apply_sandbox::{identifier_of, snapshot_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

const GAME: &str = r#"[[entry]]
fragment = "game.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
"#;
const NIX: &str = r#"[[entry]]
fragment = "nix.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "nix-rule.md"
target = ".claude/rules/nix.md"
merge-type = "replace"
"#;

fn lib() -> ApplySandbox {
    let s = ApplySandbox::empty();
    s.template("game-code", GAME);
    s.template("nix", NIX);
    s.fragment("game.md", b"# Game\n\nGame rules.\n");
    s.fragment("nix.md", b"# Nix\n\nUse nix.\n");
    s.fragment("nix-rule.md", b"Nix rule.\n");
    s.commit();
    s.project_file("project.md", b"# Project\n\nOur project.\n");
    s.project_file("own-rule.md", b"Own rule.\n");
    s
}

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

fn apply_draft(s: &ApplySandbox) {
    let id = identifier_of(&s.run(&["apply", "--dry-run"]));
    ok(s, &["apply", "--yes", &id]);
}

fn drafted() -> ApplySandbox {
    let s = lib();
    ok(&s, &["draft", "add", "game-code"]);
    ok(&s, &["draft", "add", "nix"]);
    ok(
        &s,
        &["draft", "add-file", "project.md", "--target", "CLAUDE.md"],
    );
    ok(
        &s,
        &[
            "draft",
            "add-file",
            "own-rule.md",
            "--target",
            ".claude/rules/project.md",
        ],
    );
    s
}

#[test]
fn draft_apply_over_an_existing_claude_md_equals_show_out() {
    let s = lib();
    s.project_file("CLAUDE.md", b"# Mine\n\nOwner text.\n");
    ok(&s, &["draft", "add", "game-code"]);
    ok(&s, &["draft", "add", "nix"]);
    ok(
        &s,
        &["draft", "add-file", "project.md", "--target", "CLAUDE.md"],
    );
    let out = s.home().join("out");
    ok(&s, &["draft", "show", "--out", out.to_str().unwrap()]);
    apply_draft(&s);
    let shown = snapshot_of(&out);
    assert!(!shown.is_empty());
    for (path, bytes) in shown {
        let rel = path.strip_prefix(&out).unwrap_or(&path);
        assert_eq!(
            s.read(rel.to_str().unwrap()).as_bytes(),
            &bytes[..],
            "{rel:?}"
        );
    }
    assert!(s.read("CLAUDE.md").contains("Owner text."));
    assert!(!s.project().join(".ctxm/draft.toml").exists());
}

#[test]
fn own_layer_survives_an_update_and_status_is_clean() {
    let s = drafted();
    apply_draft(&s);
    s.fragment("game.md", b"# Game\n\nGame rules v2.\n");
    s.commit();
    let id = identifier_of(&s.run(&["update", "--dry-run"]));
    ok(&s, &["update", "--yes", &id]);
    let c = s.read("CLAUDE.md");
    assert!(c.contains("v2") && c.contains("Our project."), "{c}");
    assert!(
        c.find("v2").unwrap() < c.find("Our project.").unwrap(),
        "{c}"
    );
    assert_eq!(s.read(".claude/rules/project.md"), "Own rule.\n");
    let st = ok(&s, &["status"]);
    assert!(!st.contains("modified") && !st.contains("conflict"), "{st}");
}

#[test]
fn everything_out_leaves_own_text_plain_and_no_ctxm() {
    let s = drafted();
    apply_draft(&s);
    let o = s.answering("y\n", &["unapply"]);
    assert_eq!(exit_code(&o), 0, "{}{}", stderr_of(&o), stdout_of(&o));
    let c = s.read("CLAUDE.md");
    assert!(c.contains("Our project."), "{c}");
    assert!(!c.contains("Game rules") && !c.contains("Use nix"), "{c}");
    assert!(!s.project().join(".ctxm").exists());
    assert_eq!(s.read(".claude/rules/project.md"), "Own rule.\n");
}

#[test]
fn a_dropped_template_leaves_with_the_owners_edit_and_never_returns() {
    let s = drafted();
    apply_draft(&s);
    s.project_file(".claude/rules/nix.md", b"Nix rule, edited by me.\n");
    ok(&s, &["draft", "remove", "nix"]);
    let rev = ok(&s, &["draft", "show"]);
    eprintln!("{rev}");
    apply_draft(&s);
    assert_eq!(s.read(".claude/rules/nix.md"), "Nix rule, edited by me.\n");
    let lock = s.read(".ctxm/ctxm.lock");
    assert!(
        !lock.contains("\"nix\"") && lock.contains("game-code"),
        "{lock}"
    );
    assert!(!s.read("CLAUDE.md").contains("Use nix"));
    s.fragment("game.md", b"# Game\n\nGame rules v2.\n");
    s.fragment("nix-rule.md", b"Nix rule v2.\n");
    s.commit();
    let id = identifier_of(&s.run(&["update", "--dry-run"]));
    ok(&s, &["update", "--yes", &id]);
    assert_eq!(s.read(".claude/rules/nix.md"), "Nix rule, edited by me.\n");
    assert!(!s.read("CLAUDE.md").contains("Use nix"));
}

#[test]
fn a_dropped_template_with_untouched_files_is_given_back() {
    let s = drafted();
    apply_draft(&s);
    ok(&s, &["draft", "remove", "nix"]);
    apply_draft(&s);
    assert!(!s.project().join(".claude/rules/nix.md").exists());
    assert!(!s.read("CLAUDE.md").contains("Use nix"));
}

#[test]
fn unapply_template_keeps_an_edited_or_deleted_file_and_the_template_leaves() {
    let s = lib();
    let apply = |name: &str| {
        let id = identifier_of(&s.run(&["apply", name, "--dry-run"]));
        ok(&s, &["apply", name, "--yes", &id]);
    };
    apply("game-code");
    apply("nix");
    s.project_file(".claude/rules/nix.md", b"Mine.\n");
    let r = s.run(&["unapply", "--template", "nix", "--dry-run"]);
    let review = stdout_of(&r);
    eprintln!("{review}");
    ok(
        &s,
        &["unapply", "--template", "nix", "--yes", &identifier_of(&r)],
    );
    assert_eq!(s.read(".claude/rules/nix.md"), "Mine.\n");
    assert!(!s.read(".ctxm/ctxm.lock").contains("\"nix\""));
    s.fragment("nix-rule.md", b"v2\n");
    s.fragment("game.md", b"# Game\n\nv2\n");
    s.commit();
    let id = identifier_of(&s.run(&["update", "--dry-run"]));
    ok(&s, &["update", "--yes", &id]);
    assert_eq!(s.read(".claude/rules/nix.md"), "Mine.\n");
}

#[test]
fn a_deleted_file_of_a_dropped_template_stays_deleted() {
    let s = drafted();
    apply_draft(&s);
    std::fs::remove_file(s.project().join(".claude/rules/nix.md")).unwrap();
    ok(&s, &["draft", "remove", "nix"]);
    apply_draft(&s);
    assert!(!s.project().join(".claude/rules/nix.md").exists());
    assert!(!s.read(".ctxm/ctxm.lock").contains("\"nix\""));
}
