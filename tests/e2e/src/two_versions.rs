//! A project whose templates read two versions of `coding` that write one entry (REQ-010 d, g),
//! for the tests of what `status` and every review warn of through the binary, and the server's
//! tests of its plan replies, which give the clashing template names of their own
//! (`two_versions_library_of`).

mod clashing;

use crate::apply_sandbox::ApplySandbox;
use crate::expected_runs::agreed;
use crate::release_tags::{release, ReleaseTag};

pub use clashing::{at, link, Clashing, CODING, CONTENT_MARK};

/// A library with `coding` released as 2.0 and 3.0, `python` (never released) linking `coding@2.0`
/// and `godot` linking `coding@3.0`, and an empty project.
pub fn two_versions_library() -> ApplySandbox {
    two_versions_library_of(&CODING)
}

/// `two_versions_library` with the clashing template named as `clashing` says.
pub fn two_versions_library_of(clashing: &Clashing) -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    clashing::release_clashing(&sandbox, clashing);
    sandbox.template("python", &link(&at(clashing.template, "2.0")));
    sandbox.template("godot", &link(&at(clashing.template, "3.0")));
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
    release_python_1_0(&sandbox, "coding");
    for template in ["python@1.0", "godot"] {
        agreed(&sandbox, &["apply", template]);
    }
    release_python_1_1_on_3_0(&sandbox, "coding");
    sandbox
}

/// A project holding `python@1.1` and `godot`, where the older `python@1.0` links `coding@2.0` as
/// 1.1 does: an update back to it is a downgrade that keeps the clash.
pub fn two_versions_after_a_second_release() -> ApplySandbox {
    let sandbox = two_versions_library();
    release_python_1_0(&sandbox, "coding");
    release_python(&sandbox, "coding", &PYTHON_1_1_ON_2_0);
    for template in ["python@1.1", "godot"] {
        agreed(&sandbox, &["apply", template]);
    }
    sandbox
}

/// A release of `python` that links one version of the clashing template.
pub struct PythonRelease {
    pub version: &'static str,
    /// The version of the clashing template it links.
    pub links: &'static str,
    /// Seconds since the Unix epoch: a greater one is a newer release.
    pub released_at: i64,
}

const PYTHON_1_0: PythonRelease = PythonRelease {
    version: "1.0",
    links: "2.0",
    released_at: 100,
};

const PYTHON_1_1_ON_3_0: PythonRelease = PythonRelease {
    version: "1.1",
    links: "3.0",
    released_at: 300,
};

const PYTHON_1_1_ON_2_0: PythonRelease = PythonRelease {
    version: "1.1",
    links: "2.0",
    released_at: 300,
};

/// Releases `python` 1.0, which links version 2.0 of `clashing`.
pub fn release_python_1_0(sandbox: &ApplySandbox, clashing: &str) {
    release_python(sandbox, clashing, &PYTHON_1_0);
}

/// Releases `python` 1.1, which links version 3.0 of `clashing` only: the remedy of the clash.
pub fn release_python_1_1_on_3_0(sandbox: &ApplySandbox, clashing: &str) {
    release_python(sandbox, clashing, &PYTHON_1_1_ON_3_0);
}

/// Writes `python` linking the release's version of `clashing` under a comment of its own, so no
/// other release shares its file; commits it and tags the commit as `python@<version>`.
pub fn release_python(sandbox: &ApplySandbox, clashing: &str, made: &PythonRelease) {
    let PythonRelease {
        version,
        links,
        released_at,
    } = made;
    let manifest = format!("# python@{version}\n{}", link(&at(clashing, links)));
    sandbox.template("python", &manifest);
    let commit = sandbox.commit();
    let tag = ReleaseTag::on(&commit, "python", version).at(*released_at);
    release(&sandbox.library, &tag);
}
