//! `getDraftPreview` on a draft that pins a template to a commit the library cannot open
//! (REQ-010 A1.4, D8, 4K; network-security rule 13): the id of an annotated tag object, or digits
//! two commits share. The draft preview is the API's plan that opens a commit pin a project
//! recorded (`getIncoming` moves every template, so it opens none, and no operation takes a
//! commit to move to), and it refuses as `422 plan-refused` with the template named, in the
//! words `ctxm draft show` prints, and writes nothing.

use ctxm_e2e::apply_sandbox::{snapshot_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::stderr_of;
use ctxm_e2e::object_ids::{commit_sharing_digits_with_head, tag_object_on_head};
use ctxm_e2e::server_sandbox::Served;

use super::draft_support::{ask, drafted_at_a_fixed_second, GAME_CODE};
use super::oracle::contract;

const DRAFT: &str = ".ctxm/draft/draft.toml";

/// The draft with the commit pin of `game-code`, the library's head as the draft took it from
/// the lock, written as `commit`. Panics unless the draft pins `game-code` to the head.
fn pin_in_draft(sandbox: &ApplySandbox, commit: &str) {
    let table = format!("[pins.{GAME_CODE}]\ncommit = \"");
    let pinned = format!("{table}{}\"", sandbox.library.head());
    let draft = sandbox.read(DRAFT);
    assert!(draft.contains(&pinned), "{draft}");
    let hostile = draft.replacen(&pinned, &format!("{table}{commit}\""), 1);
    sandbox.project_file(DRAFT, hostile.as_bytes());
}

/// Asks for the draft's preview and expects the refusal to be the line `ctxm draft show`
/// prints, naming `game-code`, with the home and the library as they were.
fn refused_as_draft_show_refuses(sandbox: &ApplySandbox, problem: &str) {
    let server = Served::start(sandbox);
    let (home, library) = (
        snapshot_of(sandbox.home()),
        snapshot_of(sandbox.library.path()),
    );

    let reply = ask(&server, sandbox, "/projects/draft");

    assert_eq!(reply.status, 422, "{}", reply.text());
    let refused = contract().check("getDraftPreview", &reply);
    assert_eq!(refused["error"], "plan-refused");
    let message = refused["message"].as_str().unwrap();
    let named = "template `game-code`: the project pins the template to the commit";
    assert!(message.starts_with(named), "{message}");
    assert!(message.contains(problem), "{message}");
    let shown = stderr_of(&sandbox.run(&["draft", "show"]));
    assert!(shown.contains(&format!("error: {message}\n")), "{shown}");
    assert_eq!(snapshot_of(sandbox.home()), home);
    assert_eq!(snapshot_of(sandbox.library.path()), library);
}

/// catches: the API's refusal of a draft pin that is a tag object's id naming no template,
/// or answered with a word the contract does not list (4Kd inspection r1, proposal 2).
#[test]
fn a_draft_pin_that_is_a_tag_objects_id_is_refused_naming_the_template() {
    let sandbox = drafted_at_a_fixed_second();
    let tag_object = tag_object_on_head(&sandbox.library);
    pin_in_draft(&sandbox, &tag_object);

    refused_as_draft_show_refuses(&sandbox, "which the library does not hold");
}

/// catches: the API's refusal of a draft pin that two commits share naming no template, or
/// planned at a guess (4Kd inspection r1, proposal 2).
#[test]
fn a_draft_pin_of_digits_two_commits_share_is_refused_naming_the_template() {
    let sandbox = drafted_at_a_fixed_second();
    let digits = commit_sharing_digits_with_head(&sandbox.library);
    pin_in_draft(&sandbox, &digits);

    refused_as_draft_show_refuses(&sandbox, "which is ambiguous in the library");
}
