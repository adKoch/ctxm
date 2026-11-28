//! Every operation of the contract, by tag, as `query_fields.rs` calls it: with the query fields
//! it declares, and the writes with bodies they would store, so only an added field stands in the
//! way of an answer or a write.

use ctxm_e2e::served_machine::{ServedMachine, CONFLICTED, INCOMING};
use serde_json::{json, Value};

use super::author_support::{rules, save};
use super::oracle::contract;

/// An operation of the contract, called with only the fields it declares.
pub struct Call {
    pub operation: &'static str,
    pub method: &'static str,
    pub target: String,
    pub body: Option<Value>,
}

/// The operations tagged `library`, on the machine's library at its head.
pub fn library_calls(served: &ServedMachine) -> Vec<Call> {
    let head = served.machine.sandbox.library.head();
    let template = |name: &str, text: &str| save(name, &head, rules(text));
    vec![
        get("getLibrary", "/library"),
        get("listTemplates", "/templates"),
        get("getTemplate", "/templates/detail?name=rust"),
        get("previewTemplate", "/templates/preview?name=rust"),
        get("listTemplateVersions", "/templates/versions?name=rust"),
        get("getFragment", "/fragments?path=rust/CLAUDE.md"),
        get("getTemplateForEditing", "/templates/edit?name=rust"),
        post("composeTemplate", "/templates/compose", composed()),
        post(
            "setTemplateDescription",
            "/templates/description",
            described(&head),
        ),
        post(
            "createTemplate",
            "/templates/new",
            template("team", "# Team\n"),
        ),
        post(
            "saveTemplate",
            "/templates/edit",
            template("rust", "# Rust\n"),
        ),
        post(
            "checkTemplate",
            "/templates/check?save=new",
            template("team", "# Team\n"),
        ),
    ]
}

/// The operations tagged `projects`, on the conflicted project but for the incoming read; the
/// resolution is the one its plan reviewed.
pub fn project_calls(served: &ServedMachine) -> Vec<Call> {
    let conflicted = served.project_query(CONFLICTED);
    let incoming = served.project_query(INCOMING);
    let resolution = resolution(served);
    let resolved = reviewed(served, resolution.clone());
    vec![
        get("listProjects", "/projects"),
        get("getProjectStatus", format!("/projects/status{conflicted}")),
        get("getLocalDiff", format!("/projects/diff{conflicted}")),
        get("getIncoming", format!("/projects/incoming{incoming}")),
        get("getDraftPreview", format!("/projects/draft{conflicted}")),
        get(
            "getConflict",
            format!("/projects/conflict{conflicted}&file=CLAUDE.md"),
        ),
        post("planResolution", "/projects/resolution/plan", resolution),
        post("resolveConflict", "/projects/resolution", resolved),
    ]
}

fn get(operation: &'static str, target: impl Into<String>) -> Call {
    Call {
        operation,
        method: "GET",
        target: target.into(),
        body: None,
    }
}

fn post(operation: &'static str, target: impl Into<String>, body: Value) -> Call {
    Call {
        method: "POST",
        body: Some(body),
        ..get(operation, target)
    }
}

fn composed() -> Value {
    json!({"name": "team", "sources": [{"template": "rust", "follow": true}]})
}

fn described(head: &str) -> Value {
    json!({"name": "rust", "readAt": head, "description": "# Rust"})
}

/// The conflicted project's `CLAUDE.md` resolved to text without markers.
fn resolution(served: &ServedMachine) -> Value {
    let project = served.project(CONFLICTED);
    let content = json!({"encoding": "utf-8", "text": "# Resolved\n"});
    json!({"project": project.to_string_lossy(), "file": "CLAUDE.md", "content": content})
}

/// `resolution` with the `planId` its review gave, as the UI sends it once the user confirmed.
fn reviewed(served: &ServedMachine, mut resolution: Value) -> Value {
    let plan = served
        .server
        .post("/projects/resolution/plan", &resolution.to_string());
    let review = contract().check("planResolution", &plan);
    resolution["planId"] = review["planId"].clone();
    resolution
}
