//! A project with several templates and an own part (REQ-009 §2a.4, §2a.7): `getProjectStatus`
//! names every template of a file and the own layer by its own marker; `getIncoming` plans both
//! templates together, as `ctxm update --dry-run` does.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::server_sandbox::Served;
use serde_json::{json, Value};

use super::cli::{records, shown};
use super::draft_support::{applied_together, ask, ok, GAME_CODE, NIX};
use super::oracle::contract;

fn label(name: &str) -> Value {
    json!({ "raw": name, "shown": name })
}

#[test]
fn the_status_lists_the_templates_in_order_and_the_own_layer_apart() {
    let sandbox = applied_together();
    let server = Served::start(&sandbox);

    let body = contract().check(
        "getProjectStatus",
        &ask(&server, &sandbox, "/projects/status"),
    );

    let names = shown(&body["templates"], "name");
    assert_eq!(names, [GAME_CODE, NIX]);
    let files = body["files"].as_array().unwrap();
    let claude = files.iter().find(|file| file["path"]["raw"] == "CLAUDE.md");
    let claude = claude.expect("CLAUDE.md is managed");
    assert_eq!(claude["templates"], json!([label(GAME_CODE), label(NIX)]));
    assert_eq!(claude["own"], true);
}

#[test]
fn the_status_files_match_ctxm_status() {
    let sandbox = applied_together();
    let server = Served::start(&sandbox);

    let body = contract().check(
        "getProjectStatus",
        &ask(&server, &sandbox, "/projects/status"),
    );

    let cli = sandbox.run(&["--porcelain", "status"]);
    let files = body["files"].as_array().unwrap().iter().map(|file| {
        let mut writers = vec![file["template"]["shown"].as_str().unwrap().to_string()];
        let others = file["templates"].as_array().unwrap().iter().skip(1);
        writers.extend(others.map(|name| name["shown"].as_str().unwrap().to_string()));
        if file["own"] == true {
            writers.push(".".to_string());
        }
        let path = file["path"]["shown"].as_str().unwrap().to_string();
        let state = file["state"].as_str().unwrap().to_string();
        [vec![path, state], writers].concat()
    });
    assert_eq!(files.collect::<Vec<_>>(), records(&cli, "file"));
}

#[test]
fn the_incoming_update_plans_both_templates_with_the_identifier_of_ctxm_update() {
    let sandbox = applied_together();
    sandbox.fragment("game.md", b"# Game\n\nGame rules, newer.\n");
    sandbox.fragment("nix.md", b"# Nix\n\nUse nix, newer.\n");
    sandbox.commit();
    let server = Served::start(&sandbox);

    let reply = ask(&server, &sandbox, "/projects/incoming");

    assert_eq!(reply.status, 200, "{}", reply.text());
    let body = contract().check("getIncoming", &reply);
    assert_eq!(body["templates"], json!([label(GAME_CODE), label(NIX)]));
    assert_eq!(body["template"], label(GAME_CODE));
    assert_eq!(body["upToDate"], false);
    let dry_run = sandbox.run(&["--porcelain", "update", "--dry-run"]);
    assert_eq!(body["planId"], records(&dry_run, "plan")[0][3]);
    let lines = body["lines"].as_array().unwrap();
    for newer in ["+Game rules, newer.", "+Use nix, newer."] {
        assert!(lines.iter().any(|line| line == newer), "{lines:?}");
    }
}

/// catches: `getIncoming` calling a project up to date because the first template has nothing new,
/// or still not up to date once the whole update was applied: the verdict is made once, over
/// every template of the plan, as `ctxm update` makes it.
#[test]
fn the_incoming_update_is_not_up_to_date_while_one_template_moved_and_is_after_the_update() {
    let sandbox = applied_together();
    sandbox.fragment("nix.md", b"# Nix\n\nUse nix, newer.\n");
    sandbox.commit();
    let server = Served::start(&sandbox);

    let before = contract().check("getIncoming", &ask(&server, &sandbox, "/projects/incoming"));

    assert_eq!(before["upToDate"], false, "only `nix` moved: {before}");
    let identifier = before["planId"].as_str().expect("a plan identifier");
    ok(&sandbox, &["update", "--yes", identifier]);
    let after = contract().check("getIncoming", &ask(&server, &sandbox, "/projects/incoming"));
    assert_eq!(after["upToDate"], true, "{after}");
    assert_eq!(after["files"], json!([]));
}

const AGENT_TOML: &str = "\
[template]
format = 2

[variables]
target_file = \"AGENTS.md\"

[presets.claude]
target_file = \"CLAUDE.md\"

[presets.codex]
target_file = \"AGENTS.md\"

[[entry]]
fragment = \"agent.md\"
target = \"{{ target_file }}\"
merge-type = \"replace\"
";

// catches: `getProjectStatus` or `getIncoming` dropping preset lists, canonical labels, or
// structured `instances` when a project applies multiple preset instances of one template.
#[test]
fn preset_instances_carry_presets_labels_and_instances_in_status_and_incoming() {
    let sandbox = ApplySandbox::empty();
    sandbox.template("agent", AGENT_TOML);
    sandbox.fragment("agent.md", b"# Agent\n");
    sandbox.commit();
    ok(&sandbox, &["draft", "add", "agent", "-p", "claude"]);
    ok(&sandbox, &["draft", "add", "agent", "-p", "codex"]);
    let id = identifier_of(&sandbox.run(&["apply", "--dry-run"]));
    ok(&sandbox, &["apply", "--yes", &id]);
    sandbox.fragment("agent.md", b"# Agent v2\n");
    sandbox.commit();
    let server = Served::start(&sandbox);

    let status = contract().check(
        "getProjectStatus",
        &ask(&server, &sandbox, "/projects/status"),
    );
    assert_eq!(status["templates"][0]["presets"], json!([label("claude")]));
    assert_eq!(status["templates"][0]["label"], label("agent(claude)"));
    assert_eq!(status["templates"][1]["label"], label("agent(codex)"));

    let incoming = contract().check("getIncoming", &ask(&server, &sandbox, "/projects/incoming"));
    assert_eq!(incoming["template"], label("agent(claude)"));
    assert_eq!(
        incoming["templates"],
        json!([label("agent(claude)"), label("agent(codex)")])
    );
    assert_eq!(incoming["instances"][0]["template"], label("agent"));
    assert_eq!(
        incoming["instances"][0]["presets"],
        json!([label("claude")])
    );
    assert_eq!(incoming["instances"][1]["label"], label("agent(codex)"));
    let dry_run = sandbox.run(&["--porcelain", "update", "--dry-run"]);
    assert_eq!(incoming["planId"], records(&dry_run, "plan")[0][3]);
}
