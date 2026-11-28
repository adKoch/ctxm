//! `getDraftPreview` on a draft whose pin the library no longer answers (REQ-010 D8): the apply
//! refuses the plan (`ApplyError::Pin`), which reaches the API as `PreviewError::Plan`, so the
//! preview is refused as `422 plan-refused`, as `ctxm draft show` refuses it, and nothing is written.

use ctxm_e2e::apply_sandbox::{snapshot_of, ApplySandbox};
use ctxm_e2e::release_tags::{move_release, release, ReleaseTag};
use ctxm_e2e::server_sandbox::Served;

use super::draft_support::{ask, drafted, NIX};
use super::oracle::contract;

const DRAFT: &str = ".ctxm/draft/draft.toml";

/// catches: a draft's pin refused by the apply (a release that moved since it was pinned) given a
/// word the contract does not list for `getDraftPreview`, or planned at the moved release.
#[test]
fn a_draft_pinned_to_a_release_that_moved_is_refused_as_plan_refused_and_writes_nothing() {
    let sandbox = pinned_draft("1.0");
    sandbox.fragment("nix.md", b"# Nix\n\nUse nix, after 1.0.\n");
    let later = sandbox.commit();
    move_release(
        &sandbox.library,
        &ReleaseTag::on(&later, NIX, "1.0").at(200),
    );
    let server = Served::start(&sandbox);
    let (home, library) = (
        snapshot_of(sandbox.home()),
        snapshot_of(sandbox.library.path()),
    );

    let reply = ask(&server, &sandbox, "/projects/draft");

    assert_eq!(reply.status, 422, "{}", reply.text());
    let refused = contract().check("getDraftPreview", &reply);
    assert_eq!(refused["error"], "plan-refused");
    let message = refused["message"].as_str().unwrap();
    assert!(
        message.contains(&later),
        "the refusal names where the release moved: {message}"
    );
    assert_eq!(snapshot_of(sandbox.home()), home);
    assert_eq!(snapshot_of(sandbox.library.path()), library);
}

/// The drafted project with `nix` released as `version` at the library's head and the draft
/// pinning it there, as `draft.toml` format 2 keeps a pin.
fn pinned_draft(version: &str) -> ApplySandbox {
    let sandbox = drafted();
    let head = sandbox.library.head();
    release(
        &sandbox.library,
        &ReleaseTag::on(&head, NIX, version).at(100),
    );
    let draft = sandbox.read(DRAFT);
    let (_, rest) = draft.split_once('\n').expect("a format line");
    let pinned = format!(
        "version = 2\n{rest}\n[pins.{NIX}]\nversion = \"{version}\"\ncommit = \"{head}\"\n"
    );
    sandbox.project_file(DRAFT, pinned.as_bytes());
    sandbox
}
