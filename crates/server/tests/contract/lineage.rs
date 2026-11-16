//! What a template inherits from (TSK-131, REQ-006) in `listTemplates` and `getTemplate`: direct
//! and indirect links, a diamond, forked-from sources one of which was deleted, a template with
//! nothing to list, and broken ones that still answer.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::server_sandbox::Served;
use serde_json::{json, Value};

use super::oracle::contract;

fn linking(names: &[&str]) -> String {
    let links = names
        .iter()
        .map(|name| format!("[[entry]]\nlink = \"{name}\"\n"));
    links.collect()
}

fn label(text: &str) -> Value {
    json!({"raw": text, "shown": text})
}

fn direct(template: &str) -> Value {
    json!({"kind": "direct", "template": label(template), "inLibrary": true})
}

fn indirect(template: &str, via: &str) -> Value {
    json!({"kind": "indirect", "template": label(template), "via": label(via), "inLibrary": true})
}

/// `game-code` → `agents-metawork` → `agents-base`; `both` links `agents-base` and
/// `agents-metawork`; `diamond` links `agents-metawork` and `agents-review`, which both link
/// `agents-base`; `plain` links nothing; `broken` cannot be read; `looping` links itself through
/// `loop-back`; `twins` links `twin-b` and `twin-c`, which link each other; `dangling` links a
/// missing template.
fn library() -> (ApplySandbox, Served) {
    let sandbox = ApplySandbox::empty();
    sandbox.template("agents-base", "");
    sandbox.template("agents-metawork", &linking(&["agents-base"]));
    sandbox.template("agents-review", &linking(&["agents-base"]));
    sandbox.template("game-code", &linking(&["agents-metawork"]));
    sandbox.template("both", &linking(&["agents-base", "agents-metawork"]));
    sandbox.template("diamond", &linking(&["agents-metawork", "agents-review"]));
    sandbox.template("twins", &linking(&["twin-b", "twin-c"]));
    sandbox.template("twin-b", &linking(&["twin-c"]));
    sandbox.template("twin-c", &linking(&["twin-b"]));
    sandbox.template("plain", "[template]\ndescription = \"Nothing inherited\"\n");
    sandbox.template("broken", "[[entry]]\nnope = 1\n");
    sandbox.template("looping", &linking(&["loop-back"]));
    sandbox.template("loop-back", &linking(&["looping"]));
    sandbox.template("dangling", &linking(&["nothing"]));
    sandbox.commit();
    let server = Served::start(&sandbox);
    (sandbox, server)
}

/// Each template of the list answer by its raw name.
fn listed(server: &Served) -> Vec<(String, Value)> {
    let body = contract().check("listTemplates", &server.get("/templates"));
    let templates = body["templates"].as_array().unwrap().iter();
    let named = templates.map(|t| (t["name"]["raw"].as_str().unwrap().to_string(), t.clone()));
    named.collect()
}

fn summary_of(server: &Served, name: &str) -> Value {
    let found = listed(server)
        .into_iter()
        .find(|(listed, _)| listed == name);
    found.expect("listed").1
}

fn lineage_of(server: &Served, name: &str) -> Value {
    let target = format!("/templates/detail?name={name}");
    contract().check("getTemplate", &server.get(&target))["lineage"].clone()
}

#[test]
fn a_chain_lists_the_direct_link_and_the_one_reached_through_it_in_both_answers() {
    let (_sandbox, server) = library();
    let expected = json!({
        "ancestors": [direct("agents-metawork"), indirect("agents-base", "agents-metawork")],
        "problem": null,
    });
    assert_eq!(summary_of(&server, "game-code")["lineage"], expected);
    assert_eq!(lineage_of(&server, "game-code"), expected);
}

#[test]
fn a_template_reached_both_ways_is_listed_once_as_direct() {
    let (_sandbox, server) = library();
    let ancestors = json!([direct("agents-base"), direct("agents-metawork")]);
    assert_eq!(lineage_of(&server, "both")["ancestors"], ancestors);
    assert_eq!(
        summary_of(&server, "both")["lineage"]["ancestors"],
        ancestors
    );
}

#[test]
fn a_diamond_lists_the_shared_template_once_via_the_first_link_reaching_it() {
    let (_sandbox, server) = library();
    let ancestors = json!([
        direct("agents-metawork"),
        direct("agents-review"),
        indirect("agents-base", "agents-metawork"),
    ]);
    assert_eq!(lineage_of(&server, "diamond")["ancestors"], ancestors);
}

#[test]
fn a_cycle_between_two_linked_templates_is_reported_as_the_preview_refuses_it() {
    let (_sandbox, server) = library();
    let cycle = "templates link in a cycle: twin-b -> twin-c -> twin-b";
    assert_eq!(summary_of(&server, "twins")["lineage"]["problem"], cycle);
    let preview = server.get("/templates/preview?name=twins");
    assert_eq!(
        contract().check("previewTemplate", &preview)["message"],
        cycle
    );
}

#[test]
fn a_copy_of_two_sources_lists_both_as_forked_and_a_deleted_one_as_not_in_the_library() {
    let (sandbox, server) = library();
    let source_commit = sandbox.library.head();
    let copy = |template: &str| json!({"template": template, "follow": false});
    let request = json!({"name": "copied", "sources": [copy("agents-base"), copy("plain")]});
    let reply = server.post("/templates/compose", &request.to_string());
    assert_eq!(reply.status, 201, "{}", reply.text());
    sandbox
        .library
        .remove("local/templates/plain/template.toml");
    sandbox.commit();
    let forked = |template: &str, in_library: bool| {
        let commit = label(&source_commit);
        json!({"kind": "forked", "template": label(template), "commit": commit, "inLibrary": in_library})
    };
    let ancestors = lineage_of(&server, "copied")["ancestors"].clone();
    assert_eq!(
        ancestors,
        json!([forked("agents-base", true), forked("plain", false)])
    );
    assert_eq!(
        summary_of(&server, "copied")["lineage"]["ancestors"],
        ancestors
    );
}

#[test]
fn nothing_to_list_is_an_empty_lineage_and_a_broken_template_keeps_its_problem() {
    let (_sandbox, server) = library();
    let plain = summary_of(&server, "plain");
    assert_eq!(plain["lineage"], json!({"ancestors": [], "problem": null}));
    let broken = summary_of(&server, "broken");
    assert!(broken["problem"]
        .as_str()
        .unwrap()
        .contains("template.toml is invalid"));
    assert_eq!(broken["lineage"], Value::Null);
}

#[test]
fn a_cycle_or_a_missing_linked_template_is_reported_and_never_fails_the_answers() {
    let (_sandbox, server) = library();
    let looping = summary_of(&server, "looping");
    assert_eq!(looping["problem"], Value::Null);
    let cycle = "templates link in a cycle: looping -> loop-back -> looping";
    assert_eq!(looping["lineage"]["problem"], cycle);
    let dangling = lineage_of(&server, "dangling");
    let missing = json!({"kind": "direct", "template": label("nothing"), "inLibrary": false});
    assert_eq!(dangling["ancestors"], json!([missing]));
    let words = "template `dangling` links `nothing`, which does not exist";
    assert_eq!(dangling["problem"], words);
}
