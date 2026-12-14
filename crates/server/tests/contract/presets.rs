//! Format-2 templates, presets and target-rendering previews (`getTemplate` and `previewTemplate`,
//! contract 0.8.0, REQ-014): `format`, `presets`, `preset=` query composition, `unrendered`
//! targets, unknown/unreadable preset refusals (`422 library-error`), and escaped hostile values.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::server_sandbox::Served;
use serde_json::json;

use super::oracle::contract;

const FORMAT2_AGENT: &str = "\
[template]
format = 2
description = \"Agent rules\"

[variables]
target_file = \"AGENTS.md\"
tone = \"neutral\"

[presets.strict]
tone = \"strict\"

[[entry]]
fragment = \"agent/rules.md\"
target = \"{{ target_file }}\"
merge-type = \"markdown-merge\"
render = true

[[entry]]
fragment = \"agent/notes.md\"
target = \"{{ project.name }}-notes.md\"
merge-type = \"replace\"
";

fn write_preset(sandbox: &ApplySandbox, name: &str, text: &str) {
    let dir = sandbox.library.path().join("local/presets");
    std::fs::create_dir_all(&dir).expect("presets dir");
    std::fs::write(dir.join(format!("{name}.toml")), text).expect("preset file");
}

fn format2_library() -> (ApplySandbox, Served) {
    let sandbox = ApplySandbox::empty();
    sandbox.template("agent", FORMAT2_AGENT);
    sandbox.fragment("agent/rules.md", b"# Rules ({{ tone }})\n");
    sandbox.fragment("agent/notes.md", b"# Notes\n");
    write_preset(
        &sandbox,
        "claude",
        "[preset]\ndescription = \"Claude\\u001bcode\"\n\n[variables]\ntarget_file = \"CLAUDE.md\"\n",
    );
    write_preset(
        &sandbox,
        "strict",
        "[preset]\ndescription = \"Library strict\"\n\n[variables]\ntone = \"library\"\n",
    );
    sandbox.commit();
    let server = Served::start(&sandbox);
    (sandbox, server)
}

// catches: `getTemplate` omitting `format` or `presets`, failing to override library presets with
// template-local presets of the same name, or emitting unescaped control characters in preset text.
#[test]
fn get_template_returns_format_and_merged_presets_with_escaped_descriptions() {
    let (_sandbox, server) = format2_library();
    let body = contract().check("getTemplate", &server.get("/templates/detail?name=agent"));
    assert_eq!(body["format"], 2);
    let presets = body["presets"].as_array().unwrap();
    assert_eq!(presets.len(), 2);
    assert_eq!(presets[0]["name"]["raw"], "claude");
    assert_eq!(presets[0]["source"], "library");
    assert_eq!(presets[0]["description"]["shown"], "Claude\\u{1b}code");
    assert_eq!(presets[1]["name"]["raw"], "strict");
    assert_eq!(presets[1]["source"], "template");
    assert_eq!(presets[1]["description"], json!(null));
    assert_eq!(presets[1]["variables"][0]["value"]["raw"], "strict");
}

// catches: `previewTemplate` ignoring `preset=`, failing to render format-2 targets, or not
// flagging targets with unfilled variables (`project.name`) as `unrendered: true`.
#[test]
fn preview_template_applies_presets_and_marks_unrendered_targets() {
    let (_sandbox, server) = format2_library();
    let reply = server.get("/templates/preview?name=agent&preset=claude,strict");
    assert_eq!(reply.status, 200, "{}", reply.text());
    let body = contract().check("previewTemplate", &reply);
    assert_eq!(
        body["presets"],
        json!([
            {"raw": "claude", "shown": "claude"},
            {"raw": "strict", "shown": "strict"}
        ])
    );
    let entries = body["entries"].as_array().unwrap();
    assert_eq!(entries[0]["target"]["raw"], "CLAUDE.md");
    assert_eq!(entries[0]["unrendered"], false);
    assert_eq!(entries[1]["target"]["raw"], "{{ project.name }}-notes.md");
    assert_eq!(entries[1]["unrendered"], true);
}

// catches: an unknown or unreadable preset in `previewTemplate` answered with 200 or 500 instead
// of `422 library-error`.
#[test]
fn preview_template_refuses_unknown_or_unreadable_presets_with_library_error() {
    let (sandbox, server) = format2_library();
    let unknown = server.get("/templates/preview?name=agent&preset=missing");
    assert_eq!(unknown.status, 422, "{}", unknown.text());
    let body = contract().check("previewTemplate", &unknown);
    assert_eq!(body["error"], "library-error");

    write_preset(&sandbox, "broken", "not valid toml = = =");
    sandbox.commit();
    let broken = server.get("/templates/preview?name=agent&preset=broken");
    assert_eq!(broken.status, 422, "{}", broken.text());
    let body = contract().check("previewTemplate", &broken);
    assert_eq!(body["error"], "library-error");
}
