//! Milestone 4 (REQ-001 section 6): what the web UI resolves through `ctxm serve`, `ctxm status`
//! then sees; a reviewed resolution whose plan changed is refused with nothing written; a marker
//! left in the content is refused; a template name with a `.git` segment is `400 invalid-name`
//! and the library gets no commit (TSK-018, TSK-046, TSK-047).

use std::path::Path;

use ctxm_e2e::apply_sandbox::snapshot_of;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::served_machine::{ServedMachine, CONFLICTED};

const RESOLVED: &str = "## Rules\n\nBe both.\n\n## Style\n\nShort lines for team core.\n";

fn resolution(project: &Path, text: &str) -> String {
    format!(
        r#""project":{:?},"file":"CLAUDE.md","content":{{"encoding":"utf-8","text":{:?}}}"#,
        project.to_string_lossy(),
        text
    )
}

fn plan_id(review: &str) -> String {
    let start = review.find(r#""planId":""#).expect("a plan id") + r#""planId":""#.len();
    review[start..start + 64].to_string()
}

fn status_of_conflicted(served: &ServedMachine) -> (i32, String) {
    let output = served.machine.in_project(CONFLICTED, "", &["status"]);
    (exit_code(&output), stdout_of(&output))
}

#[test]
fn a_resolution_sent_to_the_server_is_what_status_then_sees() {
    let served = ServedMachine::start();
    let project = served.project(CONFLICTED);
    let (code, before) = status_of_conflicted(&served);
    assert_eq!(code, 2, "{before}");
    assert!(before.contains("conflicted") && before.contains("CLAUDE.md"));

    let body = resolution(&project, RESOLVED);
    let review = served
        .server
        .post("/projects/resolution/plan", &format!("{{{body}}}"));
    assert_eq!(review.status, 200, "{}", review.text());
    let written = served.server.post(
        "/projects/resolution",
        &format!(r#"{{{body},"planId":"{}"}}"#, plan_id(&review.text())),
    );
    assert_eq!(written.status, 200, "{}", written.text());

    assert_eq!(served.machine.read(CONFLICTED, "CLAUDE.md"), RESOLVED);
    let (code, after) = status_of_conflicted(&served);
    assert_eq!(code, 0, "{after}");
    assert!(!after.contains("conflicted"), "{after}");
}

#[test]
fn a_resolution_whose_file_or_content_changed_after_the_review_writes_nothing() {
    let served = ServedMachine::start();
    let project = served.project(CONFLICTED);
    let body = resolution(&project, RESOLVED);
    let review = served
        .server
        .post("/projects/resolution/plan", &format!("{{{body}}}"));
    let plan = plan_id(&review.text());

    // The file changes on disk between the review and the confirmation.
    served
        .machine
        .write(CONFLICTED, "CLAUDE.md", "edited behind the page\n");
    let before = snapshot_of(&project);
    let refused = served.server.post(
        "/projects/resolution",
        &format!(r#"{{{body},"planId":"{plan}"}}"#),
    );
    assert_eq!(refused.status, 409, "{}", refused.text());
    assert!(
        refused.text().contains("plan-changed"),
        "{}",
        refused.text()
    );
    assert_eq!(snapshot_of(&project), before);

    // The content changes: the reviewed identifier no longer fits.
    let other = resolution(&project, "## Rules\n\nSomething else.\n");
    let refused = served.server.post(
        "/projects/resolution",
        &format!(r#"{{{other},"planId":"{plan}"}}"#),
    );
    assert_eq!(refused.status, 409, "{}", refused.text());
    assert_eq!(snapshot_of(&project), before);
    let (code, status) = status_of_conflicted(&served);
    assert_eq!(
        code,
        2,
        "{status}: {}",
        stderr_of(&served.machine.in_project(CONFLICTED, "", &["status"]))
    );
}

#[test]
fn content_that_still_holds_a_marker_is_refused_naming_the_line() {
    let served = ServedMachine::start();
    let project = served.project(CONFLICTED);
    let before = snapshot_of(&project);
    let marked = "## Rules\n\n<<<<<<< ours\nBe both.\n=======\nx\n>>>>>>> theirs\n";

    let review = served.server.post(
        "/projects/resolution/plan",
        &format!("{{{}}}", resolution(&project, marked)),
    );

    assert!(review.status >= 400, "{}", review.text());
    assert!(review.text().contains("markers-left"), "{}", review.text());
    assert!(review.text().contains("line 3"), "{}", review.text());
    assert_eq!(snapshot_of(&project), before);
}

#[test]
fn a_git_segment_in_a_template_name_is_an_invalid_name_and_adds_no_commit() {
    let served = ServedMachine::start();
    let library = &served.machine.sandbox.library;
    let commits = library.commit_count();
    let head = library.head();

    for name in [".git", "a/.git", ".git/b"] {
        for follow in [false, true] {
            let reply = served.server.post(
                "/templates/compose",
                &format!(
                    r#"{{"name":{name:?},"sources":[{{"template":"rust","follow":{follow}}}]}}"#
                ),
            );
            assert_eq!(reply.status, 400, "{name} {follow}: {}", reply.text());
            assert!(reply.text().contains("invalid-name"), "{}", reply.text());
            assert!(reply.text().contains(".git"), "{}", reply.text());
        }
    }
    assert_eq!(library.commit_count(), commits);
    assert_eq!(library.head(), head);
}
