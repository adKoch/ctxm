//! A template's versions and a template read at one (REQ-010 §2.7, A1.2): `listTemplateVersions`
//! against `ctxm show`, and `getTemplate` and `previewTemplate` at a version against what that
//! release holds and the core's `flatten_at`.

use ctxm_core::library::{flatten_at, Library, TemplateReference};
use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::released_templates::{release_each, CODING_AS_ACCEPTED, CODING_ORDER_ACCEPTED};
use ctxm_e2e::server_sandbox::Served;
use ctxm_library_git::GitLibrary;
use serde_json::{json, Value};

use super::cli::records;
use super::oracle::contract;
use super::versions_support::{versioned, STATES};

/// catches: the API orders a template's versions otherwise than `ctxm show` (by commit, by text,
/// or numbers alone), so the selector's latest is not the one the CLI applies.
#[test]
fn the_versions_are_the_ones_ctxm_show_lists_the_latest_first() {
    let sandbox = ApplySandbox::empty();
    release_each(&sandbox.library, &CODING_AS_ACCEPTED);
    let server = Served::start(&sandbox);

    let reply = server.get("/templates/versions?name=coding");
    let body = contract().check("listTemplateVersions", &reply);

    let listed: Vec<Vec<String>> = body["versions"]
        .as_array()
        .unwrap()
        .iter()
        .map(fields)
        .collect();
    let cli = records(&sandbox.run(&["--porcelain", "show", "coding"]), "version");
    let cli: Vec<Vec<String>> = cli
        .into_iter()
        .map(|mut record| record.split_off(1))
        .collect();
    assert_eq!(listed, cli);
    let order: Vec<&str> = listed.iter().map(|release| release[0].as_str()).collect();
    assert_eq!(order, CODING_ORDER_ACCEPTED);
}

/// A release as the porcelain `version` record prints it after the template's name.
fn fields(release: &Value) -> Vec<String> {
    let text = |field: &str| release[field].as_str().unwrap().to_string();
    vec![
        text("version"),
        text("commit"),
        release["releasedAt"].to_string(),
    ]
}

/// catches: a template never released is refused, or a name the library does not hold is
/// answered with no versions, so a mistyped name reads as an unreleased template.
#[test]
fn a_template_never_released_has_no_versions_and_an_unknown_one_is_not_found() {
    let versioned = versioned();
    versioned.sandbox.template("draft", "");
    versioned.sandbox.commit();

    let draft = versioned.read("listTemplateVersions", "/templates/versions?name=draft");
    assert_eq!(draft["versions"], json!([]));
    let unknown = versioned.refused(
        "listTemplateVersions",
        "/templates/versions?name=nothing",
        404,
    );
    assert_eq!(unknown["error"], "template-not-found");
}

/// catches: a read at a version answers the template as the library holds it now, or as
/// another release does, so an earlier version shows today's entries or commit.
#[test]
fn a_template_at_a_version_is_its_template_toml_at_that_release() {
    let versioned = versioned();
    let read = |query: &str| {
        let target = format!("/templates/detail?name=coding{query}");
        said(&versioned.read("getTemplate", &target))
    };
    let [two, three] = &versioned.released;
    let head = versioned.sandbox.library.head();

    assert_eq!(read("&version=2.0"), json!(["2.0", two, STATES[0], 1]));
    assert_eq!(read("&version=3.0"), json!(["3.0", three, STATES[1], 2]));
    assert_eq!(read(""), json!([null, head, STATES[2], 1]));
    let at_three = versioned.read("getTemplate", "/templates/detail?name=coding&version=3.0");
    assert_eq!(
        at_three["lineage"]["ancestors"][0]["template"]["raw"],
        "extra"
    );
}

/// What a template's answer says of the state it was read in: the version, the commit, the
/// description and how many entries it has.
fn said(body: &Value) -> Value {
    let entries = body["items"].as_array().unwrap().len();
    json!([
        body["version"],
        body["commit"],
        body["description"]["raw"],
        entries
    ])
}

/// catches: the preview at a version is flattened otherwise than `flatten_at`, the core function
/// behind `ctxm show <template>@<version>` (as the library is now, or without the versioned link).
#[test]
fn the_preview_at_a_version_is_what_flatten_at_reads() {
    let versioned = versioned();
    let opened = GitLibrary::open(versioned.sandbox.library.path()).expect("the library");
    for version in ["2.0", "3.0"] {
        let target = format!("/templates/preview?name=coding&version={version}");
        let body = versioned.read("previewTemplate", &target);

        let reference = TemplateReference::parse(&format!("coding@{version}")).unwrap();
        let flattened = flatten_at(Library::of(&opened), &reference).expect("flattened");
        let fragments: Vec<&str> = flattened
            .flattened
            .entries
            .iter()
            .map(|entry| entry.fragment.as_str())
            .collect();
        let entries = body["entries"].as_array().unwrap().iter();
        let shown: Vec<&str> = entries
            .map(|entry| entry["fragment"]["raw"].as_str().unwrap())
            .collect();
        assert_eq!(shown, fragments, "{version}");
        assert_eq!(
            (&body["template"]["raw"], &body["version"]),
            (&json!("coding"), &json!(version))
        );
    }
}
