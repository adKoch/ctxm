//! Projects whose plans read two versions of one template (REQ-010 d; behaviour
//! `use-two-versions`), for the plan replies' clash tests. The library, built through the
//! `ctxm` binary and release tags: the clashing template (`coding`) released as 2.0 and 3.0, one
//! fragment to one target; `python` released as 1.0 linking `coding@2.0` and as 1.1 linking
//! `coding@3.0`; `tools`, never released, linking `python@1.0`; `godot`, never released, linking
//! `coding@3.0`. So `godot` beside `tools` or `python@1.0` reads both versions of `coding`, and
//! only a project that lists `python` itself can move it to 1.1, the remedy.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::expected_runs::{agreed, ok, snapshots};
use ctxm_e2e::release_tags::{release, ReleaseTag};
use ctxm_e2e::server_sandbox::{Reply, Served};
use serde_json::{json, Value};

use super::cli::records;
use super::draft_support::ask;
use super::oracle::contract;

/// The two plan replies, each by its path and the contract's name of its operation.
pub const PLAN_REPLIES: [(&str, &str); 2] = [
    ("/projects/incoming", "getIncoming"),
    ("/projects/draft", "getDraftPreview"),
];

/// The template two versions of which clash, with the one entry both versions write. The
/// names are the test's to choose: a hostile case gives its own.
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

pub const TOOLS: &str = "tools";
pub const GODOT: &str = "godot";
pub const PYTHON: &str = "python";

/// What the clashing fragment holds as of a version, before the version: a test that must not
/// see a fragment's content in a reply looks for it.
pub const CONTENT_MARK: &str = "KEY=as-of-";

/// The library of this file's header for `clashing`; nothing is applied yet.
pub fn two_versions_library(clashing: &Clashing) -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    for (version, released_at) in [("2.0", 100), ("3.0", 200)] {
        write_clashing(&sandbox, clashing, version);
        release_head(&sandbox, clashing.template, (version, released_at));
    }
    for (version, linked, released_at) in [("1.0", "2.0", 300), ("1.1", "3.0", 400)] {
        sandbox.template(PYTHON, &link(&at(clashing.template, linked)));
        release_head(&sandbox, PYTHON, (version, released_at));
    }
    sandbox.template(TOOLS, &link("python@1.0"));
    sandbox.template(GODOT, &link(&at(clashing.template, "3.0")));
    sandbox.commit();
    sandbox
}

/// `tools` and `godot` applied, and a draft that adds `python`: the update's plan and the
/// draft's both read the two versions, with no remedy (the link to the older one is inside
/// `tools`).
pub fn side_by_side(clashing: &Clashing) -> ApplySandbox {
    let sandbox = two_versions_library(clashing);
    agreed(&sandbox, &["apply", TOOLS]);
    agreed(&sandbox, &["apply", GODOT]);
    ok(&sandbox, &["draft", "add", PYTHON]);
    sandbox
}

/// `python` applied at 1.0 and `godot` added by the draft: the draft's plan reads both versions
/// of `coding`, and `python@1.1` would remove the clash.
pub fn python_held_godot_drafted() -> ApplySandbox {
    let sandbox = two_versions_library(&CODING);
    agreed(&sandbox, &["apply", "python@1.0"]);
    ok(&sandbox, &["draft", "add", GODOT]);
    sandbox
}

/// Releases `python` as 1.3, its newest, then takes that commit's tree out of the library's
/// objects: the release is listed (its tag and commit are whole) and cannot be opened, as after
/// a bad copy of the library. A plan that reads `python` at 1.0 does not need it; the remedy
/// trial of a clash under `python@1.0` does.
pub fn lose_newest_python(sandbox: &ApplySandbox) -> String {
    sandbox.template(PYTHON, "# as of 1.3\n");
    release_head(sandbox, PYTHON, ("1.3", 500));
    sandbox.template(PYTHON, "# after 1.3\n");
    sandbox.commit();
    let repository = sandbox.library.repository();
    let tree = repository.revparse_single("refs/tags/python@1.3^{tree}");
    let tree = tree.expect("the release's tree").id().to_string();
    let objects = repository.path().join("objects");
    std::fs::remove_file(objects.join(&tree[..2]).join(&tree[2..])).expect("a loose tree");
    tree
}

/// A plan reply of `server` for the sandbox's project, with every file of the home and the
/// library as it was before the request.
pub fn asked(server: &Served, sandbox: &ApplySandbox, path: &str) -> Reply {
    let before = snapshots(sandbox, sandbox.home());
    let reply = ask(server, sandbox, path);
    assert_eq!(snapshots(sandbox, sandbox.home()), before, "{path} wrote");
    reply
}

/// The body of a plan reply that answered, checked against the contract.
pub fn answered(server: &Served, sandbox: &ApplySandbox, (path, operation): (&str, &str)) -> Value {
    let reply = asked(server, sandbox, path);
    assert_eq!(reply.status, 200, "{}", reply.text());
    contract().check(operation, &reply)
}

/// The group the two versions of `clashing` make, as a reply holds it when every name is shown
/// as it is written; `removed_by` is the remedy or null.
pub fn group_of(clashing: &Clashing, removed_by: Value) -> Value {
    json!({
        "template": plain(clashing.template),
        "replaced": { "kind": "version", "version": "2.0" },
        "used": { "kind": "version", "version": "3.0" },
        "removedBy": removed_by,
        "entries": [{ "fragment": plain(clashing.fragment), "target": plain(clashing.target) }],
    })
}

/// The fields of the `clash` record `ctxm status --porcelain` prints for a reply's group
/// (`docs/cli.md`): what the reply shows, in the record's order.
pub fn porcelain_clash(group: &Value) -> Vec<String> {
    let shown = |label: &Value| label["shown"].as_str().expect("a label").to_string();
    let mut fields = vec![shown(&group["template"])];
    fields.extend(pin_fields(&group["replaced"]));
    fields.extend(pin_fields(&group["used"]));
    let remedy = &group["removedBy"];
    fields.extend(match remedy.is_null() {
        true => [String::new(), String::new()],
        false => [shown(&remedy["release"]), shown(&remedy["links"])],
    });
    for entry in group["entries"].as_array().expect("entries") {
        fields.extend([shown(&entry["fragment"]), shown(&entry["target"])]);
    }
    fields
}

/// A pin's word, then its version or its commit, or nothing for a pin with neither.
fn pin_fields(pin: &Value) -> [String; 2] {
    let text = |field: &Value| field.as_str().unwrap_or_default().to_string();
    let named = match pin["version"].is_null() {
        true => text(&pin["commit"]),
        false => text(&pin["version"]),
    };
    [text(&pin["kind"]), named]
}

/// The `clash` records `ctxm status` prints for the project.
pub fn status_clashes(sandbox: &ApplySandbox) -> Vec<Vec<String>> {
    records(&sandbox.run(&["--porcelain", "status"]), "clash")
}

/// A label of text the core shows as it is written.
pub fn plain(text: &str) -> Value {
    json!({ "raw": text, "shown": text })
}

fn at(template: &str, version: &str) -> String {
    format!("{template}@{version}")
}

/// A `template.toml` holding one link; `json!` quotes as TOML's basic string does.
fn link(reference: &str) -> String {
    format!("[[entry]]\nlink = {}\n", json!(reference))
}

/// Writes the clashing template as of `version`: its one entry, the fragment naming the version.
fn write_clashing(sandbox: &ApplySandbox, clashing: &Clashing, version: &str) {
    let (fragment, target) = (json!(clashing.fragment), json!(clashing.target));
    let manifest = format!("[[entry]]\nfragment = {fragment}\ntarget = {target}\n");
    sandbox.template(clashing.template, &manifest);
    let content = format!("{CONTENT_MARK}{version}\n");
    sandbox.fragment(clashing.fragment, content.as_bytes());
}

/// Commits the library and tags the commit as the release of `template`.
fn release_head(sandbox: &ApplySandbox, template: &str, (version, released_at): (&str, i64)) {
    let commit = sandbox.commit();
    let tag = ReleaseTag::on(&commit, template, version).at(released_at);
    release(&sandbox.library, &tag);
}
