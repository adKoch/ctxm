//! `saveTemplate` refused by the state of the library rather than by the request: a file another
//! template uses, and uncommitted user work, which stays as it was.

use super::author_support::{authoring, rules, save};
use super::oracle::contract;

#[test]
fn a_file_another_template_uses_is_a_shared_fragment() {
    let (sandbox, server) = authoring();
    sandbox.template(
        "other",
        "[[entry]]\nfragment = \"rust/CLAUDE.md\"\ntarget = \"CLAUDE.md\"\n",
    );
    let head = sandbox.commit();
    let reply = server.post(
        "/templates/edit",
        &save("rust", &head, rules("# New\n")).to_string(),
    );
    assert_eq!(reply.status, 409, "{}", reply.text());
    assert_eq!(
        contract().check("saveTemplate", &reply)["error"],
        "shared-fragment"
    );
    assert_eq!(sandbox.library.head(), head);
}

#[test]
fn uncommitted_user_work_on_a_written_path_refuses_the_save_and_stays() {
    let (sandbox, server) = authoring();
    let head = sandbox.library.head();
    sandbox.fragment("rust/CLAUDE.md", b"# My own edit\n");
    let reply = server.post(
        "/templates/edit",
        &save("rust", &head, rules("# New\n")).to_string(),
    );
    assert_eq!(reply.status, 409, "{}", reply.text());
    assert_eq!(
        contract().check("saveTemplate", &reply)["error"],
        "unsaved-changes"
    );
    assert_eq!(sandbox.library.head(), head);
    let disk = sandbox
        .library
        .path()
        .join("local/fragments/rust/CLAUDE.md");
    assert_eq!(std::fs::read(disk).unwrap(), b"# My own edit\n");
}
