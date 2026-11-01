//! The library side read: `getLibrary`, `listTemplates`, `getTemplate`, `previewTemplate`,
//! `getFragment`, against the contract and against `ctxm templates` and `ctxm show`.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::server_sandbox::{encoded, Served};
use ctxm_e2e::update_sandbox::committed_rust;
use serde_json::json;

use super::cli::{records, shown};
use super::oracle::contract;

/// `docs` links `rust` and has a description.
const DOCS: &str = "[template]\ndescription = \"Docs for\\tall\"\n\n[[entry]]\nlink = \"rust\"\n";

/// Template `rust` (`update_sandbox`), `docs`, a skill folder and a `.env` fragment.
pub fn library() -> (ApplySandbox, Served) {
    let sandbox = committed_rust();
    sandbox.template("docs", DOCS);
    sandbox.fragment("skills/review/SKILL.md", b"# Review\n");
    sandbox.fragment("secrets/.env", b"KEY=1\n");
    sandbox.commit();
    let server = Served::start(&sandbox);
    (sandbox, server)
}

#[test]
fn the_library_is_the_one_the_cli_names_at_its_current_commit() {
    let (sandbox, server) = library();
    let body = contract().check("getLibrary", &server.get("/library"));
    let cli = records(&sandbox.run(&["--porcelain", "templates"]), "library");
    assert_eq!(
        cli[0],
        [
            body["origin"].as_str().unwrap(),
            body["path"]["shown"].as_str().unwrap()
        ]
    );
    assert_eq!(body["commit"], sandbox.library.head());
}

#[test]
fn the_templates_are_the_ones_ctxm_templates_lists() {
    let (sandbox, server) = library();
    let body = contract().check("listTemplates", &server.get("/templates"));
    let cli = records(&sandbox.run(&["--porcelain", "templates"]), "template");
    let names: Vec<Vec<String>> = shown(&body["templates"], "name")
        .into_iter()
        .map(|name| vec![name])
        .collect();
    assert_eq!(names, cli);
    assert_eq!(body["templates"][0]["description"]["raw"], "Docs for\tall");
    assert_eq!(
        body["templates"][0]["description"]["shown"],
        "Docs for\\tall"
    );
}

#[test]
fn a_template_is_shown_as_its_template_toml_writes_it() {
    let (_sandbox, server) = library();
    let body = contract().check("getTemplate", &server.get("/templates/detail?name=rust"));
    assert_eq!(
        body["variables"],
        json!([{"name": {"raw": "team", "shown": "team"}, "value": {"raw": "core", "shown": "core"}}])
    );
    let first = &body["items"][0];
    assert_eq!(
        (first["kind"].as_str(), first["mergeType"].as_str()),
        (Some("fragment"), Some("markdown-merge"))
    );
    assert_eq!(body["items"][1]["mergeType"], json!(null));
    let docs = contract().check("getTemplate", &server.get("/templates/detail?name=docs"));
    assert_eq!(
        docs["items"],
        json!([{"kind": "link", "template": {"raw": "rust", "shown": "rust"}}])
    );
}

#[test]
fn the_preview_is_what_ctxm_show_prints() {
    let (sandbox, server) = library();
    let body = contract().check(
        "previewTemplate",
        &server.get("/templates/preview?name=docs"),
    );
    let cli = sandbox.run(&["--porcelain", "show", "docs"]);
    let entries = body["entries"].as_array().unwrap().iter().map(|entry| {
        let rendering = if entry["rendered"] == true {
            "rendered"
        } else {
            "plain"
        };
        let label = |field: &str| entry[field]["shown"].as_str().unwrap().to_string();
        let merge_type = entry["mergeType"].as_str().unwrap().to_string();
        vec![
            label("fragment"),
            label("target"),
            merge_type,
            rendering.to_string(),
            label("source"),
        ]
    });
    assert_eq!(entries.collect::<Vec<_>>(), records(&cli, "entry"));
    assert_eq!(records(&cli, "variable"), [["team", "core"]]);
    assert_eq!(body["variables"][0]["value"]["raw"], "core");
}

#[test]
fn a_fragment_file_comes_with_its_content_and_flag() {
    let (_sandbox, server) = library();
    let body = contract().check("getFragment", &server.get("/fragments?path=rust/check.sh"));
    assert_eq!(body["executable"], true);
    assert_eq!(
        body["content"],
        json!({"encoding": "utf-8", "text": "#!/bin/sh\ncargo check\n"})
    );
}

#[test]
fn a_directory_fragment_lists_its_files() {
    let (_sandbox, server) = library();
    let body = contract().check("getFragment", &server.get("/fragments?path=skills/review"));
    assert_eq!(body["kind"], "directory");
    let file = "skills/review/SKILL.md";
    assert_eq!(body["files"], json!([{"raw": file, "shown": file}]));
}

#[test]
fn a_denylisted_fragment_is_listed_with_its_content_withheld() {
    let (_sandbox, server) = library();
    let path = encoded("secrets/.env");
    let body = contract().check(
        "getFragment",
        &server.get(&format!("/fragments?path={path}")),
    );
    assert_eq!(
        (&body["withheld"], &body["content"]),
        (&json!(true), &json!(null))
    );
}

#[test]
fn what_is_not_in_the_library_is_not_found() {
    let (_sandbox, server) = library();
    let cases = [
        (
            "getTemplate",
            "/templates/detail?name=nothing",
            "template-not-found",
        ),
        (
            "previewTemplate",
            "/templates/preview?name=nothing",
            "template-not-found",
        ),
        (
            "getFragment",
            "/fragments?path=nothing.md",
            "fragment-not-found",
        ),
    ];
    for (operation, target, word) in cases {
        let reply = server.get(target);
        assert_eq!(reply.status, 404, "{target}");
        assert_eq!(contract().check(operation, &reply)["error"], word);
    }
}

#[test]
fn a_name_that_is_not_canonical_is_a_bad_request() {
    let (_sandbox, server) = library();
    let target = format!("/templates/detail?name={}", encoded("../rust"));
    let body = contract().check("getTemplate", &server.get(&target));
    assert_eq!(body["error"], "invalid-name");
    let missing = contract().check("getTemplate", &server.get("/templates/detail"));
    assert_eq!(missing["error"], "bad-request");
}

#[test]
fn a_name_with_a_git_segment_is_an_invalid_name_on_a_read() {
    let (_sandbox, server) = library();
    let reads = [
        ("getTemplate", "/templates/detail"),
        ("previewTemplate", "/templates/preview"),
    ];
    for (operation, path) in reads {
        for name in ["a/.git", ".GIT/x"] {
            let reply = server.get(&format!("{path}?name={}", encoded(name)));
            assert_eq!(reply.status, 400, "{operation} {name}: {}", reply.text());
            let refused = contract().check(operation, &reply);
            assert_eq!(refused["error"], "invalid-name");
            assert!(reply.text().contains("`.git`"), "{}", reply.text());
        }
    }
}
