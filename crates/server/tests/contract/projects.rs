//! The project side read: `listProjects`, `getProjectStatus`, `getLocalDiff`, `getIncoming` and
//! `getConflict` on two registered projects, one conflicted, against `ctxm status`, `ctxm diff`
//! and `ctxm update --dry-run`.

use ctxm_e2e::cli_sandbox::exit_code;
use ctxm_e2e::served_machine::{ServedMachine, CONFLICTED, INCOMING, LOCAL_RULES};
use serde_json::json;

use super::cli::{lines, records, shown, strings};
use super::oracle::contract;

#[test]
fn the_projects_are_the_registered_ones_with_their_templates() {
    let served = ServedMachine::start();
    let body = contract().check("listProjects", &served.server.get("/projects"));
    let paths: Vec<String> = [CONFLICTED, INCOMING]
        .iter()
        .map(|name| served.project(name).to_string_lossy().into_owned())
        .collect();
    assert_eq!(shown(&body["projects"], "path"), paths);
    let first = &body["projects"][0];
    assert_eq!(
        (&first["presence"], &first["templates"]),
        (
            &json!("present"),
            &json!([{"raw": "rust", "shown": "rust"}])
        )
    );
}

#[test]
fn the_status_is_what_ctxm_status_lists_with_its_exit_code() {
    let served = ServedMachine::start();
    for name in [CONFLICTED, INCOMING] {
        let reply = served
            .server
            .get(&format!("/projects/status{}", served.project_query(name)));
        let body = contract().check("getProjectStatus", &reply);
        let cli = served
            .machine
            .in_project(name, "", &["--porcelain", "status"]);
        let files = body["files"].as_array().unwrap().iter().map(|file| {
            let label = |field: &str| file[field]["shown"].as_str().unwrap().to_string();
            vec![
                label("path"),
                file["state"].as_str().unwrap().to_string(),
                label("template"),
            ]
        });
        assert_eq!(files.collect::<Vec<_>>(), records(&cli, "file"), "{name}");
        assert_eq!(body["cli"]["code"], exit_code(&cli), "{name}");
    }
}

#[test]
fn the_local_diff_is_what_ctxm_diff_prints() {
    let served = ServedMachine::start();
    let reply = served.server.get(&format!(
        "/projects/diff{}",
        served.project_query(CONFLICTED)
    ));
    let body = contract().check("getLocalDiff", &reply);
    let cli = served.machine.in_project(CONFLICTED, "", &["diff"]);
    let printed: Vec<String> = body["files"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|file| strings(&file["lines"]))
        .collect();
    assert_eq!(printed, lines(&cli));
    assert_eq!(body["files"][0]["state"], "conflicted");
    assert_eq!(body["cli"]["code"], exit_code(&cli));
}

#[test]
fn an_unchanged_project_has_no_local_diff() {
    let served = ServedMachine::start();
    let reply = served
        .server
        .get(&format!("/projects/diff{}", served.project_query(INCOMING)));
    let body = contract().check("getLocalDiff", &reply);
    assert_eq!(
        (&body["files"], &body["cli"]["meaning"]),
        (&json!([]), &json!("success"))
    );
}

#[test]
fn the_incoming_update_has_the_identifier_and_diff_of_ctxm_update() {
    let served = ServedMachine::start();
    let reply = served.server.get(&format!(
        "/projects/incoming{}",
        served.project_query(INCOMING)
    ));
    let body = contract().check("getIncoming", &reply);
    let dry_run = served
        .machine
        .in_project(INCOMING, "", &["--porcelain", "update", "--dry-run"]);
    assert_eq!(body["planId"], records(&dry_run, "plan")[0][3]);
    let changes = body["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["change"].as_str().unwrap().to_string());
    let cli_changes = records(&dry_run, "change")
        .into_iter()
        .map(|fields| fields[1].clone());
    assert_eq!(changes.collect::<Vec<_>>(), cli_changes.collect::<Vec<_>>());
    let incoming = served
        .machine
        .in_project(INCOMING, "", &["diff", "--incoming"]);
    assert_eq!(strings(&body["lines"]), lines(&incoming));
    assert_eq!(body["upToDate"], false);
}

#[test]
fn the_conflict_view_shows_the_markers_and_the_templates_side() {
    let served = ServedMachine::start();
    let query = format!("{}&file=CLAUDE.md", served.project_query(CONFLICTED));
    let body = contract().check(
        "getConflict",
        &served.server.get(&format!("/projects/conflict{query}")),
    );
    let current = body["current"]["text"].as_str().unwrap();
    assert!(
        current.contains("<<<<<<< ours") && current.contains(LOCAL_RULES),
        "{current}"
    );
    assert!(!body["rendered"]["text"]
        .as_str()
        .unwrap()
        .contains("<<<<<<<"));
    assert_eq!(body["firstMarker"]["text"], "<<<<<<< ours");
    assert_eq!(
        (&body["executable"], &body["marks"]),
        (&json!(false), &json!([]))
    );
}

#[test]
fn a_file_that_is_not_conflicted_has_no_conflict_view() {
    let served = ServedMachine::start();
    let query = format!("{}&file=check.sh", served.project_query(CONFLICTED));
    let reply = served.server.get(&format!("/projects/conflict{query}"));
    assert_eq!(reply.status, 409);
    assert_eq!(
        contract().check("getConflict", &reply)["error"],
        "not-conflicted"
    );
    let unknown = format!("{}&file=nothing.md", served.project_query(CONFLICTED));
    let reply = served.server.get(&format!("/projects/conflict{unknown}"));
    assert_eq!(
        contract().check("getConflict", &reply)["error"],
        "not-listed"
    );
}
