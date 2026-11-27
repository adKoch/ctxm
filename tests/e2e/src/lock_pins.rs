//! Lock texts with a template pinned to a version (lock format 8, REQ-010 A1.4), made from the
//! text a project's lock holds, as a later ctxm or a hand edit leaves it. Nothing here checks the
//! pin: the version may be one the grammar refuses, for the tests of refusals.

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

/// `lock` with its first line, the format version, made 8.
fn in_version_pin_format(lock: &str) -> String {
    let (_, rest) = lock.split_once('\n').expect("a format line");
    format!("{VERSION_PIN_FORMAT}{rest}")
}
