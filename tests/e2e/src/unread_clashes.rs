//! Projects whose version clash stays unread (REQ-010 d): the release the remedy trial would
//! read is damaged, so every plan of the project says the clashes were left out.

use crate::apply_sandbox::ApplySandbox;
use crate::expected_runs::agreed;
use crate::release_tags::{damage_manifest, lose_release_tree};
use crate::two_versions::{
    link, release_python_1_0, release_python_1_1_on_3_0, two_versions_library,
    two_versions_with_a_remedy,
};

/// `two_versions_with_a_remedy` with `docs` applied, where `python@1.1`, the release the remedy
/// reads, can no longer be read; the project's pins (`python@1.0`, the head) still can.
pub fn unreadable_remedy() -> ApplySandbox {
    let sandbox = two_versions_with_a_remedy();
    sandbox.template(
        "docs",
        "[[entry]]\nfragment = \"docs.md\"\ntarget = \"docs.md\"\n",
    );
    sandbox.fragment("docs.md", b"Docs.\n");
    sandbox.commit();
    agreed(&sandbox, &["apply", "docs"]);
    sandbox.template(
        "python",
        "# python at the head\n[[entry]]\nlink = \"coding@3.0\"\n",
    );
    sandbox.commit();
    agreed(&sandbox, &["update", "docs"]);
    let release = sandbox
        .library
        .repository()
        .revparse_single("python@1.1^{commit}");
    let commit = release.expect("a release").id().to_string();
    damage_manifest(&sandbox.library, "python", &commit);
    sandbox
}

/// A project holding `tools`, which links `python@1.0`, and `godot`, which links `coding@3.0`: a
/// clash that `python@1.1` would remove, in a library that lost the tree of that release.
/// `python` is no template of the project, so no move reaches `python@1.1`: the clash stays
/// unread after every template moves, and the library still lists its templates.
pub fn clash_whose_remedy_release_is_lost() -> ApplySandbox {
    let sandbox = two_versions_library();
    release_python_1_0(&sandbox, "coding");
    release_python_1_1_on_3_0(&sandbox, "coding");
    sandbox.template("tools", &link("python@1.0"));
    sandbox.commit();
    for template in ["tools", "godot"] {
        agreed(&sandbox, &["apply", template]);
    }
    lose_release_tree(&sandbox.library, "python", "1.1");
    sandbox
}
