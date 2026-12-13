//! Lock texts with a template pinned to a version (lock format 8, REQ-010 A1.4), made from the
//! text a project's lock holds, as a later ctxm or a hand edit leaves it, and sandboxes of a
//! project locked so against a library whose release of that version is there, moved or gone.
//! Nothing here checks the pin: the version may be one the grammar refuses, for the tests of
//! refusals; `pin_template_to` writes a pin made by `object_ids` into a lock.

use crate::apply_sandbox::ApplySandbox;
use crate::legacy_sandbox::locked_by_0_7;
use crate::release_tags::{move_release, release, ReleaseTag};
use crate::released_templates::commit_template;

const LOCK: &str = ".ctxm/ctxm.lock";

/// The format the pins below need.
const VERSION_PIN_FORMAT: &str = "version = 8\n";

/// `lock` with `template` pinned to `version` at the commit the lock records for it, in format 8.
/// Panics when `lock` lists no such template with `source = "local"`.
pub fn pinned_to_version(lock: &str, template: &str, version: &str) -> String {
    let table = format!("name = \"{template}\"\nsource = \"local\"\n");
    assert!(
        lock.contains(&table),
        "the lock lists no template {template}"
    );
    let pinned = format!("{table}version = \"{version}\"\n");
    in_version_pin_format(&lock.replacen(&table, &pinned, 1))
}

/// `lock` with its first line, the format version, made 8 (stripping any v9 `ctxm_version`).
fn in_version_pin_format(lock: &str) -> String {
    let (_, rest) = lock.split_once('\n').expect("a format line");
    let rest = match rest.strip_prefix("ctxm_version = ") {
        Some(after) => after.split_once('\n').map_or("", |(_, tail)| tail),
        None => rest,
    };
    format!("{VERSION_PIN_FORMAT}{rest}")
}

/// A project locked by 0.7 whose lock pins `coding` to version `pinned`, while the library
/// released `released` at its head: the sandbox and that commit.
pub fn pinned_to_released(pinned: &str, released: &str) -> (ApplySandbox, String) {
    let sandbox = locked_by_0_7();
    let head = sandbox.library.head();
    let tag = ReleaseTag::on(&head, "coding", released).at(100);
    release(&sandbox.library, &tag);
    let lock = pinned_to_version(&sandbox.read(LOCK), "coding", pinned);
    sandbox.project_file(LOCK, lock.as_bytes());
    (sandbox, head)
}

/// A project pinned to `coding@1.0` at the library's head, and the tag then moved to a later
/// commit: the sandbox, the recorded commit and the later one.
pub fn pinned_to_a_moved_release() -> (ApplySandbox, String, String) {
    let (sandbox, pinned) = pinned_to_released("1.0", "1.0");
    let later = commit_template(&sandbox.library, "coding", "work after 1.0");
    let moved = ReleaseTag::on(&later, "coding", "1.0").at(200);
    move_release(&sandbox.library, &moved);
    (sandbox, pinned, later)
}

/// A project pinned to `coding@1.0` whose release is gone: the library holds only `coding@0.9`.
/// The sandbox and the recorded commit.
pub fn pinned_to_a_gone_release() -> (ApplySandbox, String) {
    pinned_to_released("1.0", "0.9")
}

/// The sandbox's lock with the commit pin of `template`, the library's head, written as `pin`;
/// the other templates keep theirs. Panics unless `template` is pinned to the head.
pub fn pin_template_to(sandbox: &ApplySandbox, template: &str, pin: &str) {
    let table = format!("name = \"{template}\"\nsource = \"local\"\ncommit = \"");
    let pinned = format!("{table}{}\"", sandbox.library.head());
    let lock = sandbox.read(LOCK);
    assert!(
        lock.contains(&pinned),
        "{template} is not pinned to the head"
    );
    let hostile = lock.replacen(&pinned, &format!("{table}{pin}\""), 1);
    sandbox.project_file(LOCK, hostile.as_bytes());
}
