//! Commit ids that read like a pin and name no single commit, given as `--commit` and found in
//! a lock (REQ-010 A1.4; network-security rules 2, 3 and 13): the id of an annotated tag
//! object, which leads to a commit and is none, and digits a commit shares with another
//! object. A pin names a commit, counted by commits alone, wherever it is read: each refusal
//! exits 1, names the template and the id, and leaves the home and the library as they were
//! though a Yes was ready.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::expected_runs::{agreed, refused_despite_yes};
use ctxm_e2e::legacy_sandbox::locked_by_0_7;
use ctxm_e2e::lock_pins::pin_template_to;
use ctxm_e2e::object_ids::{
    blob_sharing_digits_with_head, commit_sharing_digits_with_head, tag_object_on_head,
};
use ctxm_e2e::released_templates::commit_template;

const LOCK: &str = ".ctxm/ctxm.lock";

/// A library holding `coding`, never released, and a project with no template yet; the library's
/// commits are signed at a fixed second, so their ids are the same on every run.
fn unapplied() -> ApplySandbox {
    let sandbox = ApplySandbox::empty().exact().signing_at_a_fixed_second();
    commit_template(&sandbox.library, "coding", "its first commit");
    sandbox
}

/// Expects every command that pins a template to a commit to refuse `commit`, saying `reason`:
/// `apply` and `draft add` in a project without the template, `update` in one that has it.
fn refused_as_a_commit_to_pin_to(
    hostile: impl Fn(&ApplySandbox) -> String,
    reason: impl Fn(&str) -> String,
) {
    for command in [&["apply"][..], &["draft", "add"]] {
        let sandbox = unapplied();
        let commit = hostile(&sandbox);
        let arguments = [command, &["coding", "--commit", &commit]].concat();
        refused_despite_yes(&sandbox, &arguments, &reason(&commit));
    }
    let sandbox = locked_by_0_7();
    let commit = hostile(&sandbox);
    let arguments = ["update", "coding", "--commit", &commit];
    refused_despite_yes(&sandbox, &arguments, &reason(&commit));
}

fn no_commit(id: &str) -> String {
    format!("template `coding`: the library holds no commit `{id}`")
}

/// catches: the id of an annotated tag taken as the commit it marks, so a pin records an id
/// that is no commit, or is refused only after something was written.
#[test]
fn the_id_of_a_tag_object_is_refused_as_a_commit_to_pin_to() {
    let whole = |sandbox: &ApplySandbox| tag_object_on_head(&sandbox.library);
    let abbreviated = |sandbox: &ApplySandbox| whole(sandbox)[..12].to_string();

    refused_as_a_commit_to_pin_to(whole, no_commit);
    refused_as_a_commit_to_pin_to(abbreviated, no_commit);
}

/// catches: a lock pin that is a tag object's id followed to the tagged commit where the
/// library is opened at it, so taking one template out plans the others at a pin that is no
/// commit and writes.
#[test]
fn a_lock_pin_that_is_a_tag_objects_id_is_refused_where_the_library_is_opened_at_it() {
    let sandbox = locked_by_0_7();
    let tag_object = tag_object_on_head(&sandbox.library);
    pin_template_to(&sandbox, "coding", &tag_object);

    let reason = format!(
        "template `coding`: the project pins the template to the commit `{tag_object}`, which \
         the library does not hold"
    );
    refused_despite_yes(&sandbox, &["unapply", "--template", "nix"], &reason);
}

/// catches: digits a blob shares with a commit refused as ambiguous, or read as anything but
/// that commit, by `--commit` or where the library is opened at a lock's pin.
#[test]
fn digits_a_commit_shares_with_a_blob_are_read_as_that_commit() {
    let applying = unapplied();
    let digits = blob_sharing_digits_with_head(&applying.library);
    agreed(&applying, &["apply", "coding", "--commit", &digits]);
    let recorded = format!("commit = \"{}\"", applying.library.head());
    assert!(applying.read(LOCK).contains(&recorded), "the full id");

    let locked = locked_by_0_7();
    let digits = blob_sharing_digits_with_head(&locked.library);
    pin_template_to(&locked, "coding", &digits);
    let taken_out = agreed(&locked, &["unapply", "--template", "nix"]);
    assert!(taken_out.contains("keeping template coding"), "{taken_out}");
}

/// catches: digits two commits share read as a guess at one of them, by `--commit` or where
/// the library is opened at a lock's pin, or refused only after something was written.
#[test]
fn digits_two_commits_share_are_refused_as_ambiguous() {
    let shared = |sandbox: &ApplySandbox| commit_sharing_digits_with_head(&sandbox.library);
    let ambiguous = |digits: &str| {
        format!("template `coding`: the commit id \"{digits}\" is ambiguous in the library")
    };

    refused_as_a_commit_to_pin_to(shared, ambiguous);

    let sandbox = locked_by_0_7();
    let digits = shared(&sandbox);
    pin_template_to(&sandbox, "coding", &digits);
    let reason = format!(
        "template `coding`: the project pins the template to the commit id \"{digits}\", which \
         is ambiguous in the library"
    );
    refused_despite_yes(&sandbox, &["unapply", "--template", "nix"], &reason);
}
