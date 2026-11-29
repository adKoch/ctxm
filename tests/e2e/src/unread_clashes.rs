//! Projects whose version clash stays unread (REQ-010 d): a release the remedy trial opens is
//! damaged or lost, so every plan of the project says the clashes were left out.

use crate::apply_sandbox::ApplySandbox;
use crate::expected_runs::agreed;
use crate::release_tags::{damage_manifest, lose_release_tree};
use crate::two_versions::{two_versions_under_tools_of, two_versions_with_a_remedy, CODING};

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

/// A project holding `tools`, which links `python@1.0`, and `godot`, which links `coding@3.0`,
/// in a library that lost the tree of `python@1.1`. The clash has no remedy (the link is inside
/// `tools`), but the trial opens `python@1.1` before it asks whether the project can change the
/// link, and that release cannot be opened. `python` is no template of the project, so no move
/// reaches `python@1.1`: the clash stays unread after every template moves, and the library
/// still lists its templates.
pub fn clash_whose_trial_release_is_lost() -> ApplySandbox {
    let sandbox = two_versions_under_tools_of(&CODING);
    for template in ["tools", "godot"] {
        agreed(&sandbox, &["apply", template]);
    }
    lose_release_tree(&sandbox.library, "python", "1.1");
    sandbox
}
