//! A refused commit pin names the template that holds it, also when it is not the template the
//! user named nor the one the library is opened at (REQ-010 A1.4, 4K; network-security rules 3
//! and 13): the second template left by `unapply --template`, the template that stays in an
//! `update`, the only template left. Each refusal exits 1 and leaves the home and the library as
//! they were though a Yes was ready; a refused commit is echoed cut.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::expected_runs::{agreed, refused_despite_yes};
use ctxm_e2e::legacy_sandbox::locked_by_0_7;
use ctxm_e2e::lock_pins::pin_template_to;
use ctxm_e2e::object_ids::{commit_sharing_digits_with_head, tag_object_on_head};
use ctxm_e2e::released_templates::commit_template;

/// The templates in the order they are applied: the first left keeps a good pin, the second
/// left gets the hostile one, the third is taken out.
const THREE: [&str; 3] = ["coding", "nix", "rust"];

/// A project with the three templates applied, in order, at the library's head.
fn three_applied() -> ApplySandbox {
    let sandbox = ApplySandbox::empty().exact().signing_at_a_fixed_second();
    for template in THREE {
        commit_template(&sandbox.library, template, "its first commit");
    }
    let head = sandbox.library.head();
    for template in THREE {
        agreed(&sandbox, &["apply", template, "--commit", &head]);
    }
    sandbox
}

fn not_held(template: &str, commit: &str) -> String {
    format!(
        "template `{template}`: the project pins the template to the commit `{commit}`, which \
         the library does not hold; restore that commit from a copy of the library"
    )
}

fn ambiguous(template: &str, digits: &str) -> String {
    format!(
        "template `{template}`: the project pins the template to the commit id \"{digits}\", \
         which is ambiguous in the library; write the pin with more digits"
    )
}

/// catches: the second template left holding a tag object's id as its pin, refused without
/// the template once the library opened at the first one's pin, or after something was written
/// (4Kd inspection r1, finding 1).
#[test]
fn a_tag_objects_id_on_the_second_template_left_is_refused_naming_it() {
    let sandbox = three_applied();
    let tag_object = tag_object_on_head(&sandbox.library);
    pin_template_to(&sandbox, "nix", &tag_object);

    let reason = not_held("nix", &tag_object);
    refused_despite_yes(&sandbox, &["unapply", "--template", "rust"], &reason);
}

/// catches: the second template left pinned to digits two commits share, refused as ambiguous
/// without the template, or read as a guess at one of them (4Kd inspection r1, finding 1).
#[test]
fn digits_two_commits_share_on_the_second_template_left_are_refused_naming_it() {
    let sandbox = three_applied();
    let digits = commit_sharing_digits_with_head(&sandbox.library);
    pin_template_to(&sandbox, "nix", &digits);

    let reason = ambiguous("nix", &digits);
    refused_despite_yes(&sandbox, &["unapply", "--template", "rust"], &reason);
}

/// catches: the template that stays in an update, pinned to a tag object's id, refused without
/// the template or naming the template updated (4Kd inspection r1, finding 1).
#[test]
fn a_tag_objects_id_on_the_template_that_stays_is_refused_naming_it() {
    let sandbox = locked_by_0_7();
    let tag_object = tag_object_on_head(&sandbox.library);
    pin_template_to(&sandbox, "nix", &tag_object);
    let head = sandbox.library.head();

    let reason = not_held("nix", &tag_object);
    refused_despite_yes(&sandbox, &["update", "coding"], &reason);
    let to_head = ["update", "coding", "--commit", &head];
    refused_despite_yes(&sandbox, &to_head, &reason);
}

/// catches: the only template left, whose pin the library is opened at, refused naming the
/// template taken out, or without a template (4Kd inspection r1, finding 1).
#[test]
fn a_tag_objects_id_on_the_only_template_left_is_refused_naming_it() {
    let sandbox = locked_by_0_7();
    let tag_object = tag_object_on_head(&sandbox.library);
    pin_template_to(&sandbox, "nix", &tag_object);

    let reason = not_held("nix", &tag_object);
    refused_despite_yes(&sandbox, &["unapply", "--template", "coding"], &reason);
}

/// catches: a `--commit` of 100 KB echoed whole on the refusal's line, or refused after a write
/// (network-security rule 3).
#[test]
fn a_commit_of_100_kb_is_refused_on_one_cut_line() {
    let sandbox = ApplySandbox::empty().exact();
    commit_template(&sandbox.library, "coding", "its first commit");
    let hostile = "f".repeat(100 * 1024);

    let cut = format!("the library holds no commit `{}...`;", &hostile[..64]);
    refused_despite_yes(&sandbox, &["apply", "coding", "--commit", &hostile], &cut);
}
