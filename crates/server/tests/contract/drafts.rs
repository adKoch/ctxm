//! `getDraftPreview` (REQ-009 §2.4, §2a.2, §2a.7): every file applying the draft would write,
//! with its content, each line's source and its difference to the file on disk, as
//! `ctxm draft show` previews it; refused without a draft or for an unregistered folder, and
//! nothing is ever written.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::server_sandbox::{encoded, Served};
use serde_json::{json, Value};

use super::cli::records;
use super::draft_support::{ask, drafted, game_code_applied, ok, GAME_CODE, NIX};
use super::oracle::contract;

/// The draft previewed after the library moved on, with the CLI's `draft` record beside it.
fn previewed() -> (ApplySandbox, Value) {
    let sandbox = drafted();
    sandbox.fragment("nix.md", b"# Nix\n\nUse nix, newer.\n");
    sandbox.commit();
    let server = Served::start(&sandbox);
    let before = sandbox.snapshot();
    let reply = ask(&server, &sandbox, "/projects/draft");
    assert_eq!(reply.status, 200, "{}", reply.text());
    assert_eq!(sandbox.snapshot(), before, "nothing is written");
    (sandbox, contract().check("getDraftPreview", &reply))
}

/// A line's source as `draft-line` prints it: the template, `.` for the own layer, else empty.
fn porcelain_source(source: &Value) -> String {
    match source["origin"].as_str().unwrap() {
        "template" => source["template"]["shown"].as_str().unwrap().to_string(),
        "own" => ".".to_string(),
        _ => String::new(),
    }
}

fn claude_md(body: &Value) -> &Value {
    let files = body["files"].as_array().unwrap();
    let found = files.iter().find(|file| file["path"]["raw"] == "CLAUDE.md");
    found.expect("CLAUDE.md is previewed")
}

#[test]
fn the_preview_is_the_plan_of_ctxm_draft_show_after_the_library_moved() {
    let (sandbox, body) = previewed();
    let draft = &records(&sandbox.run(&["--porcelain", "draft", "show"]), "draft")[0];
    let answered = [&body["draftCommit"], &body["commit"], &body["planId"]];
    let answered = answered.map(|field| field.as_str().unwrap().to_string());
    assert_eq!(answered.as_slice(), draft.as_slice());
    assert_eq!(body["libraryChanged"], true);
    let changed = body["changedTemplates"].as_array().unwrap();
    let changed: Vec<_> = changed
        .iter()
        .map(|label| label["raw"].as_str().unwrap())
        .collect();
    assert_eq!(
        changed,
        [NIX],
        "only nix follows the library; game-code is pinned by its apply"
    );
}

#[test]
fn each_line_is_marked_by_template_own_or_already_in_the_file() {
    let (sandbox, body) = previewed();
    let claude = claude_md(&body);
    let sources = claude["lineSources"].as_array().unwrap();
    let shown = sources.iter().map(porcelain_source);
    let cli = sandbox.run(&["--porcelain", "draft", "show", "CLAUDE.md"]);
    let printed = records(&cli, "draft-line")
        .into_iter()
        .map(|line| line[2].clone());
    assert_eq!(shown.collect::<Vec<_>>(), printed.collect::<Vec<_>>());
    for origin in ["template", "own"] {
        assert!(
            sources.iter().any(|source| source["origin"] == origin),
            "{sources:?}"
        );
    }
}

#[test]
fn each_file_has_its_content_and_its_difference_to_the_disk() {
    let (sandbox, body) = previewed();
    let claude = claude_md(&body);
    let content = claude["content"]["text"].as_str().unwrap();
    for part in ["Game rules.", "Use nix, newer.", "Our project."] {
        assert!(content.contains(part), "{content}");
    }
    assert_eq!(claude["managed"], true);
    let diff = claude["diff"].as_array().unwrap();
    assert_eq!(diff[0], "--- a/CLAUDE.md");
    assert!(
        diff.iter().any(|line| line == "+Use nix, newer."),
        "{diff:?}"
    );
    assert!(
        !sandbox.read("CLAUDE.md").contains("nix"),
        "the disk is unchanged"
    );
}

#[test]
fn the_preview_lists_the_drafts_templates_and_own_files() {
    let (_, body) = previewed();
    let names = |list: &Value| -> Vec<String> {
        let each = list.as_array().unwrap().iter();
        each.map(|label| label["raw"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(names(&body["templates"]), [GAME_CODE, NIX]);
    assert_eq!(names(&body["own"]), ["CLAUDE.md"]);
}

#[test]
fn no_draft_and_an_unregistered_folder_are_refused_and_nothing_is_written() {
    let sandbox = game_code_applied();
    let server = Served::start(&sandbox);
    let before = sandbox.snapshot();

    let no_draft = ask(&server, &sandbox, "/projects/draft");
    let elsewhere = sandbox.home().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let query = encoded(&elsewhere.to_string_lossy());
    let unregistered = server.get(&format!("/projects/draft?project={query}"));

    assert_eq!((no_draft.status, unregistered.status), (409, 404));
    let word = |reply| contract().check("getDraftPreview", reply)["error"].clone();
    assert_eq!(
        (word(&no_draft), word(&unregistered)),
        ("no-draft".into(), "not-registered".into())
    );
    assert_eq!(sandbox.snapshot(), before);
}

const SHARED_AGENT_TOML: &str = "\
[template]
format = 2

[presets.claude]
heading = \"Claude\"

[presets.codex]
heading = \"Codex\"

[[entry]]
fragment = \"agent.md\"
target = \"CLAUDE.md\"
merge-type = \"markdown-merge\"
render = true
";

// catches: `getDraftPreview` omitting structured `instances` or failing to emit canonical
// instance labels in `templates` and `lineSources` for preset instances.
#[test]
fn drafted_preset_instances_carry_instances_and_canonical_line_source_labels() {
    let sandbox = ApplySandbox::empty();
    sandbox.template("agent", SHARED_AGENT_TOML);
    sandbox.fragment("agent.md", b"# {{ heading }}\n\nRules for {{ heading }}.\n");
    sandbox.commit();
    ok(&sandbox, &["draft", "add", "agent", "-p", "claude"]);
    let id = identifier_of(&sandbox.run(&["apply", "--dry-run"]));
    ok(&sandbox, &["apply", "--yes", &id]);
    ok(&sandbox, &["draft", "add", "agent", "-p", "codex"]);
    let server = Served::start(&sandbox);

    let reply = ask(&server, &sandbox, "/projects/draft");
    assert_eq!(reply.status, 200, "{}", reply.text());
    let body = contract().check("getDraftPreview", &reply);
    assert_eq!(body["templates"][0]["raw"], "agent(claude)");
    assert_eq!(body["templates"][1]["raw"], "agent(codex)");
    assert_eq!(
        body["instances"][0],
        json!({
            "template": {"raw": "agent", "shown": "agent"},
            "presets": [{"raw": "claude", "shown": "claude"}],
            "label": {"raw": "agent(claude)", "shown": "agent(claude)"}
        })
    );
    let sources = claude_md(&body)["lineSources"].as_array().unwrap();
    assert!(
        sources
            .iter()
            .any(|source| source["template"]["raw"] == "agent(claude)"),
        "{sources:?}"
    );
    assert!(
        sources
            .iter()
            .any(|source| source["template"]["raw"] == "agent(codex)"),
        "{sources:?}"
    );
}
