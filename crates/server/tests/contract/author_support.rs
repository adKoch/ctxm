//! What the template editor's tests share: a library with a template of every entry kind, and the
//! entries of a save as the page writes them.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::server_sandbox::Served;
use serde_json::{json, Value};

use super::library::library;

/// `kit` links `rust` and keeps the skill folder and the `.env` fragment of `library()`.
const KIT: &str = "[[entry]]\nlink = \"rust\"\n\n[[entry]]\nfragment = \"skills/review\"\n\
                   target = \".claude/skills/review\"\n\n[[entry]]\nfragment = \"secrets/.env\"\n\
                   target = \".env\"\n";

/// `library()` with `kit`.
pub fn authoring() -> (ApplySandbox, Served) {
    let (sandbox, server) = library();
    sandbox.template("kit", KIT);
    sandbox.commit();
    (sandbox, server)
}

/// An entry with content the author wrote, stored at `<template>/<path>`.
pub fn written(path: &str, text: &str, target: &str) -> Value {
    json!({
        "kind": "written",
        "path": path,
        "content": {"encoding": "utf-8", "text": text},
        "executable": false,
        "target": target,
        "mergeType": null,
        "render": false,
    })
}

/// The entries of a template holding only its `CLAUDE.md`, with `text`.
pub fn rules(text: &str) -> Value {
    json!([written("CLAUDE.md", text, "CLAUDE.md")])
}

/// An entry keeping a fragment the template uses.
pub fn kept(fragment: &str, target: &str) -> Value {
    json!({"kind": "kept", "fragment": fragment, "target": target, "render": false})
}

/// A save of template `name` read at `read_at`, with no description and no variables.
pub fn save(name: &str, read_at: &str, entries: Value) -> Value {
    json!({"name": name, "readAt": read_at, "variables": [], "entries": entries})
}
