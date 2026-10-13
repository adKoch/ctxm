//! A write that would succeed (a reviewed resolution with its plan identifier) is refused when it
//! comes without the token, with a foreign `Host` or with a foreign `Origin`, and the project is
//! left as it was; the same request from the UI then writes (`docs/api/README.md`, Security).

use std::path::PathBuf;

use ctxm_e2e::apply_sandbox::snapshot_of;
use ctxm_e2e::served_machine::{ServedMachine, CONFLICTED, LOCAL_RULES};
use ctxm_e2e::server_sandbox::Request;
use ctxm_e2e::update_sandbox::claude_md;

/// A resolution of `game`'s `CLAUDE.md`, reviewed by the server, ready to be sent.
struct ReviewedWrite {
    served: ServedMachine,
    project: PathBuf,
    body: String,
}

impl ReviewedWrite {
    fn planned() -> Self {
        let served = ServedMachine::start();
        let project = served.project(CONFLICTED);
        let content = claude_md(LOCAL_RULES, "Short lines for team core.");
        let resolution = format!(
            r#""project":{:?},"file":"CLAUDE.md","content":{{"encoding":"utf-8","text":{:?}}}"#,
            project.to_string_lossy(),
            content
        );
        let review = served
            .server
            .post("/projects/resolution/plan", &format!("{{{resolution}}}"));
        assert_eq!(review.status, 200, "{}", review.text());
        let body = format!(r#"{{{resolution},"planId":"{}"}}"#, plan_id(&review.text()));
        Self {
            served,
            project,
            body,
        }
    }

    fn request(&self) -> Request {
        let request = self
            .served
            .server
            .request("POST", "/api/v1/projects/resolution");
        request.json(&self.body)
    }

    /// Sends `request`, expects `status`, and checks the project is unchanged; then the UI's
    /// own request writes, so the refusal was the only thing in the way.
    fn assert_refused_then_written(&self, request: Request, status: u16) {
        let before = snapshot_of(&self.project);
        let reply = self.served.server.send(request);
        assert_eq!(reply.status, status, "{}", reply.text());
        assert_eq!(snapshot_of(&self.project), before);
        let written = self.served.server.send(self.request());
        assert_eq!(written.status, 200, "{}", written.text());
        assert_ne!(snapshot_of(&self.project), before);
    }
}

fn plan_id(review: &str) -> &str {
    let start = review.find(r#""planId":""#).expect("a plan id") + r#""planId":""#.len();
    &review[start..start + 64]
}

#[test]
fn a_reviewed_resolution_without_the_token_writes_nothing() {
    let write = ReviewedWrite::planned();
    let request = write.request().without("Authorization");
    write.assert_refused_then_written(request, 401);
}

#[test]
fn a_reviewed_resolution_for_a_foreign_host_writes_nothing() {
    let write = ReviewedWrite::planned();
    let host = format!("rebound.example:{}", write.served.server.port);
    let request = write.request().header("Host", &host);
    write.assert_refused_then_written(request, 403);
}

#[test]
fn a_reviewed_resolution_from_a_foreign_origin_writes_nothing() {
    let write = ReviewedWrite::planned();
    let request = write.request().header("Origin", "https://attacker.example");
    write.assert_refused_then_written(request, 403);
}
