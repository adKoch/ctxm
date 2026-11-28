//! `getIncoming` on a project whose lock pins a version (REQ-010 §2.6, §3; network-security rule
//! 13): a release that moved or is gone since the project recorded it is never followed. The plan
//! is refused as `ctxm update --dry-run` refuses it, `422 plan-refused`, and nothing is written.

use ctxm_e2e::apply_sandbox::{snapshot_of, ApplySandbox};
use ctxm_e2e::legacy_sandbox::locked_by_0_7;
use ctxm_e2e::lock_pins::pinned_to_version;
use ctxm_e2e::release_tags::{move_release, release, ReleaseTag};
use ctxm_e2e::released_templates::commit_template;
use ctxm_e2e::server_sandbox::Served;

use super::draft_support::ask;
use super::oracle::contract;

const LOCK: &str = ".ctxm/ctxm.lock";

/// A project locked by 0.7 whose lock pins `coding` to version `pinned`, released as `released`
/// at the library's head; the sandbox and that commit.
fn pinned_to(pinned: &str, released: &str) -> (ApplySandbox, String) {
    let sandbox = locked_by_0_7();
    let head = sandbox.library.head();
    release(
        &sandbox.library,
        &ReleaseTag::on(&head, "coding", released).at(100),
    );
    let lock = pinned_to_version(&sandbox.read(LOCK), "coding", pinned);
    sandbox.project_file(LOCK, lock.as_bytes());
    (sandbox, head)
}

/// Asks for the project's incoming update and expects the refusal to name every one of `named`,
/// with the home (the project and the registry) and the library as they were.
fn refused_naming(sandbox: &ApplySandbox, named: &[&str]) {
    let server = Served::start(sandbox);
    let home = snapshot_of(sandbox.home());
    let library = snapshot_of(sandbox.library.path());

    let reply = ask(&server, sandbox, "/projects/incoming");

    assert_eq!(reply.status, 422, "{}", reply.text());
    let refused = contract().check("getIncoming", &reply);
    assert_eq!(refused["error"], "plan-refused");
    let message = refused["message"].as_str().unwrap();
    assert!(named.iter().all(|name| message.contains(name)), "{message}");
    assert_eq!(snapshot_of(sandbox.home()), home);
    assert_eq!(snapshot_of(sandbox.library.path()), library);
}

/// catches: the API's incoming update follows a tag moved since the project recorded it, so the
/// review shows a released version that changed (4C inspection r1, finding 1).
#[test]
fn an_incoming_update_from_a_release_that_moved_is_refused_and_writes_nothing() {
    let (sandbox, pinned) = pinned_to("1.0", "1.0");
    let later = commit_template(&sandbox.library, "coding", "work after 1.0");
    move_release(
        &sandbox.library,
        &ReleaseTag::on(&later, "coding", "1.0").at(200),
    );

    refused_naming(&sandbox, &[&pinned, &later]);
}

/// catches: the API's incoming update moves a template whose recorded release was deleted to an
/// older version left, with nothing said.
#[test]
fn an_incoming_update_from_a_release_that_is_gone_is_refused_and_writes_nothing() {
    let (sandbox, pinned) = pinned_to("1.0", "0.9");

    refused_naming(&sandbox, &[&pinned, "coding@1.0"]);
}
