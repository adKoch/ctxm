//! The plan replies carry their plan's clash warning (REQ-010 d; behaviour `use-two-versions`):
//! `getIncoming` and `getDraftPreview` name the two versions their templates read as
//! `ctxm status` names them, the release that removes a clash, no group where one version is
//! read, and one fixed word where the clashes could not be read. Nothing is ever written.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::expected_runs::{agreed, ok};
use serde_json::{json, Value};

use super::clash_support::{
    answered, asked, group_of, lose_newest_python, plain, python_held_godot_drafted, side_by_side,
    two_versions_library, CODING, GODOT, PLAN_REPLIES,
};
use super::cli::records;
use super::draft_support::drafted;

/// The fields of the `clash` record `ctxm status --porcelain` prints for a reply's group
/// (`docs/cli.md`): what the reply shows, in the record's order.
pub fn porcelain_clash(group: &Value) -> Vec<String> {
    let shown = |label: &Value| label["shown"].as_str().expect("a label").to_string();
    let mut fields = vec![shown(&group["template"])];
    fields.extend(pin_fields(&group["replaced"]));
    fields.extend(pin_fields(&group["used"]));
    let remedy = &group["removedBy"];
    fields.extend(match remedy.is_null() {
        true => [String::new(), String::new()],
        false => [shown(&remedy["release"]), shown(&remedy["links"])],
    });
    for entry in group["entries"].as_array().expect("entries") {
        fields.extend([shown(&entry["fragment"]), shown(&entry["target"])]);
    }
    fields
}

/// A pin's word, then its version or its commit, or nothing for a pin with neither.
fn pin_fields(pin: &Value) -> [String; 2] {
    let text = |field: &Value| field.as_str().unwrap_or_default().to_string();
    let named = match pin["version"].is_null() {
        true => text(&pin["commit"]),
        false => text(&pin["version"]),
    };
    [text(&pin["kind"]), named]
}

/// The `clash` records `ctxm status` prints for the project.
pub fn status_clashes(sandbox: &ApplySandbox) -> Vec<Vec<String>> {
    records(&sandbox.run(&["--porcelain", "status"]), "clash")
}

/// Applies the project's draft, as the owner would after reviewing it.
fn apply_the_draft(sandbox: &ApplySandbox) {
    let identifier = identifier_of(&sandbox.run(&["apply", "--dry-run"]));
    ok(sandbox, &["apply", "--yes", &identifier]);
}

/// catches: a plan reply that leaves out the clash its plan carries, or names other pins or
/// entries than the `clash` record `ctxm status` prints for the same project.
#[test]
fn both_replies_name_the_two_versions_their_templates_read_as_ctxm_status_does() {
    let sandbox = side_by_side(&CODING);
    let printed = status_clashes(&sandbox);
    assert_eq!(printed.len(), 1, "the fixture clashes: {printed:?}");

    for reply in PLAN_REPLIES {
        let clashes = answered(&sandbox, reply)["clashes"].clone();

        assert_eq!(clashes["state"], "read", "{reply:?}");
        let groups = clashes["groups"].as_array().expect("groups");
        let shown: Vec<_> = groups.iter().map(porcelain_clash).collect();
        assert_eq!(shown, printed, "{reply:?}");
        assert_eq!(groups[0]["removedBy"], Value::Null, "{reply:?}");
    }
}

/// catches: the release that removes a clash dropped from the draft's preview, or named in
/// another form than `<template>@<version>`, so the screen cannot say what to move to.
#[test]
fn a_draft_preview_names_the_release_that_removes_its_clash() {
    let sandbox = python_held_godot_drafted();

    let preview = answered(&sandbox, PLAN_REPLIES[1]);

    let remedy = json!({ "release": plain("python@1.1"), "links": plain("coding@3.0") });
    let expected = json!({ "state": "read", "groups": [group_of(&CODING, remedy)] });
    assert_eq!(preview["clashes"], expected);
}

/// catches: a commit pin of a clash sent as a version, as `now` or by another id than the full
/// one the contract's `CommitId` asks for (REQ-010 g): a draft holding `coding` at a commit
/// beside `godot`, which links `coding@3.0`.
#[test]
fn a_draft_preview_names_a_commit_against_a_version_by_the_full_commit_id() {
    let sandbox = two_versions_library(&CODING);
    agreed(&sandbox, &["apply", GODOT]);
    let commit = sandbox.library.head();
    ok(
        &sandbox,
        &["draft", "add", CODING.template, "--commit", &commit],
    );

    let preview = answered(&sandbox, PLAN_REPLIES[1]);

    let group = &preview["clashes"]["groups"][0];
    let pins = json!([group["replaced"], group["used"]]);
    let expected = json!([
        { "kind": "version", "version": "3.0", "commit": null },
        { "kind": "commit", "version": null, "commit": commit },
    ]);
    assert_eq!(pins, expected, "{}", preview["clashes"]);
    assert_eq!(group["removedBy"], Value::Null);
}

/// catches: the server finding the clashes itself from the project's lock instead of mapping
/// the plan's: the update moves `python` to 1.1, which reads one version, yet the reply warns
/// of the pins before it (or says the clashes were not read).
#[test]
fn an_update_that_leaves_one_version_answers_that_nothing_clashes() {
    let sandbox = python_held_godot_drafted();
    apply_the_draft(&sandbox);
    assert_eq!(status_clashes(&sandbox).len(), 1, "the lock's pins clash");

    let incoming = answered(&sandbox, PLAN_REPLIES[0]);

    assert_eq!(
        incoming["clashes"],
        json!({ "state": "read", "groups": [] })
    );
}

/// catches: a draft that reads one version of every template answered without `clashes`, or
/// with the unread word, so a screen shows a warning where there is none.
#[test]
fn a_draft_that_reads_one_version_of_every_template_answers_that_nothing_clashes() {
    let preview = answered(&drafted(), PLAN_REPLIES[1]);

    assert_eq!(preview["clashes"], json!({ "state": "read", "groups": [] }));
}

/// catches: a release that cannot be opened in the remedy trial refusing the reply, answered as
/// "nothing clashes", changing the plan the CLI applies, or sending the store's words (a path
/// or an object id of the library) to the page.
#[test]
fn clashes_a_plan_could_not_read_are_one_word_beside_the_plan_the_cli_makes() {
    let sandbox = side_by_side(&CODING);
    let lost_tree = lose_newest_python(&sandbox);
    let update = sandbox.run(&["--porcelain", "update", "--dry-run"]);
    let draft = sandbox.run(&["--porcelain", "draft", "show"]);
    let identifiers = [
        records(&update, "plan")[0][3].clone(),
        records(&draft, "draft")[0][2].clone(),
    ];

    for (reply, identifier) in PLAN_REPLIES.into_iter().zip(identifiers) {
        let text = asked(&sandbox, reply.0).text();
        let body = answered(&sandbox, reply);

        assert_eq!(body["clashes"], json!({ "state": "unread" }), "{reply:?}");
        assert_eq!(body["planId"], identifier.as_str(), "{reply:?}");
        let library = sandbox.library.path().to_string_lossy().into_owned();
        for store_word in [
            lost_tree.as_str(),
            library.as_str(),
            "not found",
            "python@1.3",
        ] {
            assert!(!text.contains(store_word), "{reply:?} says {store_word}");
        }
    }
}
