//! `planResolution` and `resolveConflict`: a resolution from the web UI is what `ctxm status`
//! then sees (REQ-001 section 6), and one whose plan changed in between (file, lock or content) is
//! refused with nothing written.

use std::fs;
use std::path::PathBuf;

use ctxm_core::history::{parse_lock, render_lock};
use ctxm_e2e::apply_sandbox::snapshot_of;
use ctxm_e2e::cli_sandbox::exit_code;
use ctxm_e2e::served_machine::{ServedMachine, CONFLICTED, INCOMING, LOCAL_RULES};
use ctxm_e2e::server_sandbox::Reply;
use ctxm_e2e::update_sandbox::claude_md;
use serde_json::{json, Value};

use super::cli::records;
use super::oracle::contract;

/// The user's fix: their rules kept, the markers gone.
fn fixed() -> String {
    claude_md(LOCAL_RULES, "Short lines for team core.")
}

struct Resolving {
    served: ServedMachine,
    project: PathBuf,
}

impl Resolving {
    fn conflicted() -> Self {
        let served = ServedMachine::start();
        let project = served.project(CONFLICTED);
        Self { served, project }
    }

    fn request(&self, file: &str, content: Option<&str>) -> Value {
        let mut request = json!({"project": self.project.to_string_lossy(), "file": file});
        if let Some(text) = content {
            request["content"] = json!({"encoding": "utf-8", "text": text});
        }
        request
    }

    fn plan(&self, content: Option<&str>) -> Reply {
        let request = self.request("CLAUDE.md", content).to_string();
        self.served
            .server
            .post("/projects/resolution/plan", &request)
    }

    fn reviewed_id(&self, content: Option<&str>) -> String {
        let review = contract().check("planResolution", &self.plan(content));
        review["planId"].as_str().expect("a plan id").to_string()
    }

    fn resolve(&self, content: Option<&str>, plan_id: &str) -> Reply {
        let mut request = self.request("CLAUDE.md", content);
        request["planId"] = json!(plan_id);
        self.served
            .server
            .post("/projects/resolution", &request.to_string())
    }

    fn assert_plan_changed(&self, reply: &Reply) {
        assert_eq!(reply.status, 409, "{}", reply.text());
        assert_eq!(
            contract().check("resolveConflict", reply)["error"],
            "plan-changed"
        );
    }
}

#[test]
fn a_resolution_with_content_is_what_ctxm_status_then_sees() {
    let resolving = Resolving::conflicted();
    let review = contract().check("planResolution", &resolving.plan(Some(&fixed())));
    assert_eq!(
        (&review["change"], &review["conflictsLeft"]),
        (&json!("modify"), &json!(0))
    );
    assert!(review["lines"]
        .as_array()
        .unwrap()
        .contains(&json!("-<<<<<<< ours")));
    let reply = resolving.resolve(Some(&fixed()), review["planId"].as_str().unwrap());
    let resolved = contract().check("resolveConflict", &reply);
    assert_eq!(resolved["cli"], json!({"code": 0, "meaning": "success"}));
    assert_eq!(
        fs::read_to_string(resolving.project.join("CLAUDE.md")).unwrap(),
        fixed()
    );
    let status = resolving
        .served
        .machine
        .in_project(CONFLICTED, "", &["--porcelain", "status"]);
    let claude = records(&status, "file")
        .into_iter()
        .find(|file| file[0] == "CLAUDE.md");
    assert_eq!(claude.expect("listed")[1], "modified");
    assert_eq!(exit_code(&status), 0);
}

#[test]
fn a_resolution_whose_file_changed_since_the_review_writes_nothing() {
    let resolving = Resolving::conflicted();
    let plan_id = resolving.reviewed_id(Some(&fixed()));
    let file = resolving.project.join("CLAUDE.md");
    let edited = format!("{}more\n", fs::read_to_string(&file).unwrap());
    fs::write(&file, edited).unwrap();
    let before = snapshot_of(&resolving.project);
    resolving.assert_plan_changed(&resolving.resolve(Some(&fixed()), &plan_id));
    assert_eq!(snapshot_of(&resolving.project), before);
}

#[test]
fn a_resolution_whose_lock_changed_since_the_review_writes_nothing() {
    let resolving = Resolving::conflicted();
    let plan_id = resolving.reviewed_id(Some(&fixed()));
    let lock = resolving.project.join(".ctxm/ctxm.lock");
    let mut history = parse_lock(&fs::read_to_string(&lock).unwrap()).unwrap();
    history.values.insert("team".to_string(), "web".to_string());
    fs::write(&lock, render_lock(&history).unwrap()).unwrap();
    let before = snapshot_of(&resolving.project);
    resolving.assert_plan_changed(&resolving.resolve(Some(&fixed()), &plan_id));
    assert_eq!(snapshot_of(&resolving.project), before);
}

#[test]
fn a_resolution_with_other_content_than_reviewed_writes_nothing() {
    let resolving = Resolving::conflicted();
    let plan_id = resolving.reviewed_id(Some(&fixed()));
    let before = snapshot_of(&resolving.project);
    let other = format!("{}Also this.\n", fixed());
    resolving.assert_plan_changed(&resolving.resolve(Some(&other), &plan_id));
    assert_eq!(snapshot_of(&resolving.project), before);
}

#[test]
fn markers_left_are_refused_with_or_without_content() {
    let resolving = Resolving::conflicted();
    let marked = format!("<<<<<<< ours\n{}", fixed());
    for content in [Some(marked.as_str()), None] {
        let reply = resolving.plan(content);
        assert_eq!(reply.status, 409, "{}", reply.text());
        assert_eq!(
            contract().check("planResolution", &reply)["error"],
            "markers-left"
        );
    }
}

#[test]
fn a_file_that_is_not_conflicted_cannot_be_resolved() {
    let resolving = Resolving::conflicted();
    let request = json!({"project": resolving.served.project(INCOMING).to_string_lossy(), "file": "CLAUDE.md"});
    let reply = resolving
        .served
        .server
        .post("/projects/resolution/plan", &request.to_string());
    assert_eq!(
        contract().check("planResolution", &reply)["error"],
        "not-conflicted"
    );
    let unlisted = resolving.request("nothing.md", None).to_string();
    let reply = resolving
        .served
        .server
        .post("/projects/resolution/plan", &unlisted);
    assert_eq!(
        contract().check("planResolution", &reply)["error"],
        "not-listed"
    );
}
