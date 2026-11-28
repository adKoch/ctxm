//! A project whose templates read two versions of `coding` that write one entry (REQ-010 d, g),
//! for the tests of what `status` and every review warn of through the binary.

use crate::apply_sandbox::ApplySandbox;
use crate::expected_runs::agreed;
use crate::release_tags::{release, ReleaseTag};
use crate::released_templates::{release_template, TemplateRelease};

/// A library with `coding` released as 2.0 and 3.0, `python` (never released) linking `coding@2.0`
/// and `godot` linking `coding@3.0`, and an empty project.
pub fn two_versions_library() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    for (version, released_at) in [("2.0", 100), ("3.0", 200)] {
        let made = TemplateRelease {
            template: "coding",
            version,
            released_at,
        };
        release_template(&sandbox.library, &made);
    }
    sandbox.template("python", "[[entry]]\nlink = \"coding@2.0\"\n");
    sandbox.template("godot", "[[entry]]\nlink = \"coding@3.0\"\n");
    sandbox.commit();
    sandbox
}

/// `two_versions_library` with `python` applied first, then `godot`.
pub fn two_versions_side_by_side() -> ApplySandbox {
    let sandbox = two_versions_library();
    for template in ["python", "godot"] {
        agreed(&sandbox, &["apply", template]);
    }
    sandbox
}

/// Template `both` linking `coding@2.0` and `coding@3.0`, committed: applied to an empty
/// project it is the first template, and it clashes with itself.
pub fn both_versions_in_one_template(sandbox: &ApplySandbox) {
    let manifest = "[[entry]]\nlink = \"coding@2.0\"\n\n[[entry]]\nlink = \"coding@3.0\"\n";
    sandbox.template("both", manifest);
    sandbox.commit();
}

/// What every review and `status` print for the clash of `two_versions_side_by_side`: its
/// headline with the entry under it, and its `clash` record.
pub const CLASH_HEADLINE: &str = "warning: `coding@2.0` and `coding@3.0` both write 1 entry; \
     `coding@3.0`, linked later, is used\n    `coding/notes.md` to `coding.md`\n";
pub const CLASH_RECORD: &str =
    "clash\tcoding\tversion\t2.0\tversion\t3.0\t\t\tcoding/notes.md\tcoding.md\n";

/// A project holding `python@1.0` (linking `coding@2.0`) and `godot` (linking `coding@3.0`),
/// where a newer release, `python@1.1`, links `coding@3.0` only and so removes the clash.
pub fn two_versions_with_a_remedy() -> ApplySandbox {
    let sandbox = two_versions_library();
    release_manifest(&sandbox, "1.0", "coding@2.0", 100);
    for template in ["python@1.0", "godot"] {
        agreed(&sandbox, &["apply", template]);
    }
    release_manifest(&sandbox, "1.1", "coding@3.0", 300);
    sandbox
}

/// A project holding `python@1.1` and `godot`, where the older `python@1.0` links `coding@2.0` as
/// 1.1 does: an update back to it is a downgrade that keeps the clash.
pub fn two_versions_after_a_second_release() -> ApplySandbox {
    let sandbox = two_versions_library();
    release_manifest(&sandbox, "1.0", "coding@2.0", 100);
    release_manifest(&sandbox, "1.1", "coding@2.0", 300);
    for template in ["python@1.1", "godot"] {
        agreed(&sandbox, &["apply", template]);
    }
    sandbox
}

/// Writes `python` linking `link` under a comment of its own, so no other release shares its
/// file; commits it and tags the commit as `python@<version>`.
fn release_manifest(sandbox: &ApplySandbox, version: &str, link: &str, released_at: i64) {
    let manifest = format!("# python@{version}\n[[entry]]\nlink = \"{link}\"\n");
    sandbox.template("python", &manifest);
    let commit = sandbox.commit();
    let tag = ReleaseTag::on(&commit, "python", version).at(released_at);
    release(&sandbox.library, &tag);
}
