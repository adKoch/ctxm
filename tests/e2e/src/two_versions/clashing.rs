//! The template two versions of which clash, built for any names: released as 2.0 and 3.0, one
//! fragment to one target. A hostile test gives its own names. Each fragment is one line built
//! from `CONTENT_MARK`, so a test that must not see any of a fragment's content in a reply looks
//! for the mark, and a control reply that shows the content holds it.

use crate::apply_sandbox::ApplySandbox;
use crate::release_tags::{release, ReleaseTag};

/// The template two versions of which clash, with the one entry both versions write.
#[derive(Clone, Copy)]
pub struct Clashing<'a> {
    pub template: &'a str,
    pub fragment: &'a str,
    pub target: &'a str,
}

pub const CODING: Clashing<'static> = Clashing {
    template: "coding",
    fragment: "coding/notes.md",
    target: "coding.md",
};

/// What the one line of every fragment written here holds, before the version.
pub const CONTENT_MARK: &str = "KEY=as-of-";

/// Releases the clashing template as 2.0 (time 100) and as 3.0 (time 200), each on a commit of
/// its own, the fragment's text naming the version.
pub fn release_clashing(sandbox: &ApplySandbox, clashing: &Clashing) {
    for (version, released_at) in [("2.0", 100), ("3.0", 200)] {
        write_clashing(sandbox, clashing, version);
        let commit = sandbox.commit();
        let tag = ReleaseTag::on(&commit, clashing.template, version).at(released_at);
        release(&sandbox.library, &tag);
    }
}

/// A `template.toml` holding one link.
pub(super) fn manifest_linking(reference: &str) -> String {
    format!("[[entry]]\nlink = {}\n", quoted(reference))
}

/// `template` at `version`, as a link names it.
pub(super) fn reference_at(template: &str, version: &str) -> String {
    format!("{template}@{version}")
}

fn write_clashing(sandbox: &ApplySandbox, clashing: &Clashing, version: &str) {
    let (fragment, target) = (quoted(clashing.fragment), quoted(clashing.target));
    let manifest = format!("[[entry]]\nfragment = {fragment}\ntarget = {target}\n");
    sandbox.template(clashing.template, &manifest);
    let content = format!("{CONTENT_MARK}{version}\n");
    sandbox.fragment(clashing.fragment, content.as_bytes());
}

/// TOML's basic string: quotes, backslashes and control characters escaped.
fn quoted(text: &str) -> String {
    let escaped: String = text.chars().map(escape).collect();
    format!("\"{escaped}\"")
}

fn escape(character: char) -> String {
    match character {
        '"' => "\\\"".to_string(),
        '\\' => "\\\\".to_string(),
        control if control.is_control() => format!("\\u{:04x}", u32::from(control)),
        plain => plain.to_string(),
    }
}
