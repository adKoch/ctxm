//! `checkTemplate`: a draft is planned as its save would plan it and nothing is written. Its
//! answer is the save's but for the commit, and every draft a save refuses is refused alike
//! (REQ-004 §4, ADR-019 §4).

use serde_json::{json, Value};

use super::author_refusals::refusals;
use super::author_support::{authoring, kept, save, written};
use super::oracle::contract;
use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::server_sandbox::Served;

/// A new template `base` with a hook, a script and a plain file.
fn hook_script_and_plain(read_at: &str) -> Value {
    let mut script = written("run.sh", "#!/bin/sh\ncargo test\n", "run.sh");
    script["executable"] = json!(true);
    let hook = written(
        "settings.json",
        "{\"hooks\": {}}\n",
        ".claude/settings.json",
    );
    let plain = written("CLAUDE.md", "# Rules\n", "CLAUDE.md");
    save("base", read_at, json!([hook, script, plain]))
}

/// Checks `draft` for the save `save` (`new` or `edit`), then asserts nothing was written.
fn check(sandbox: &ApplySandbox, server: &Served, save: &str, draft: &Value) -> Value {
    let head = sandbox.library.head();
    let reply = server.post(&format!("/templates/check?save={save}"), &draft.to_string());
    assert_eq!(reply.status, 200, "{}", reply.text());
    let answer = contract().check("checkTemplate", &reply);
    assert_eq!(answer["commit"], head);
    assert_unchanged(sandbox, &head);
    answer
}

fn assert_unchanged(sandbox: &ApplySandbox, head: &str) {
    assert_eq!(sandbox.library.head(), head);
    assert_eq!(sandbox.library.status_lines(), Vec::<String>::new());
}

/// The answer of a check equals the save's but for the commit.
fn without_commit(mut answer: Value) -> Value {
    answer["commit"] = Value::Null;
    answer
}

#[test]
fn a_new_draft_is_marked_as_its_save_marks_it_and_nothing_is_written() {
    let (sandbox, server) = authoring();
    let draft = hook_script_and_plain(&sandbox.library.head());
    let checked = check(&sandbox, &server, "new", &draft);
    let marks: Vec<&Value> = (0..3).map(|n| &checked["entries"][n]["marks"]).collect();
    assert_eq!(
        marks,
        [
            &json!(["claude-settings"]),
            &json!(["executable", "script"]),
            &json!([])
        ]
    );
    assert_eq!(checked["change"], "created");
    let saved = server.post("/templates/new", &draft.to_string());
    let saved = contract().check("createTemplate", &saved);
    assert_eq!(without_commit(checked), without_commit(saved));
}

#[test]
fn an_edited_draft_is_answered_as_its_save_answers_it() {
    let (sandbox, server) = authoring();
    let entries = json!([
        written("CLAUDE.md", "#!/bin/sh\n", "CLAUDE.md"),
        kept("rust/check.sh", "check.sh"),
    ]);
    let draft = save("rust", &sandbox.library.head(), entries);
    let checked = check(&sandbox, &server, "edit", &draft);
    assert_eq!(checked["change"], "changed");
    assert_eq!(checked["entries"][0]["marks"], json!(["script"]));
    let saved = server.post("/templates/edit", &draft.to_string());
    let saved = contract().check("saveTemplate", &saved);
    assert_eq!(without_commit(checked), without_commit(saved));
}

#[test]
fn every_draft_a_save_refuses_is_refused_with_the_same_word_and_nothing_written() {
    let (sandbox, server) = authoring();
    let head = sandbox.library.head();
    for refused in refusals(&head) {
        let save = if refused.operation.1 == "/templates/new" {
            "new"
        } else {
            "edit"
        };
        let body = &refused.body;
        let reply = server.post(&format!("/templates/check?save={save}"), &body.to_string());
        assert_eq!(reply.status, refused.status, "{body}: {}", reply.text());
        let answer = contract().check("checkTemplate", &reply);
        assert_eq!(answer["error"], refused.word, "{body}");
    }
    assert_unchanged(&sandbox, &head);
}

/// `save` values the operation cannot read, as a query sends them, and the text each must not
/// show: another word, none, capitals, and the deserializer's own words for a missing field.
const UNREADABLE_SAVES: [(&str, &str); 4] = [
    ("copy", "copy"),
    ("", "save="),
    ("NEW", "NEW"),
    ("missing%20field%20%60save%60", "missing field"),
];

/// catches: a `save` other than `new` or `edit` answered in other words than the contract's
/// `unreadableValue` (the stub's, axum's, the deserializer's with the value quoted, or a missing
/// `save`), in more than one line, or with anything written.
#[test]
fn a_check_for_no_known_save_is_refused_in_the_contracts_words_and_writes_nothing() {
    let (sandbox, server) = authoring();
    let head = sandbox.library.head();
    let draft = hook_script_and_plain(&head).to_string();
    for (save, kept_out) in UNREADABLE_SAVES {
        let reply = server.post(&format!("/templates/check?save={save}"), &draft);
        assert_eq!(reply.status, 400, "{save}: {}", reply.text());
        assert!(!reply.text().contains(kept_out), "{save}: {}", reply.text());
        let answer = contract().check("checkTemplate", &reply);
        let message = answer["message"].as_str().expect("a message");
        assert!(!message.contains('\n'), "{save}: {message}");
        assert_eq!(
            answer,
            contract().bad_request_example("unreadableValue"),
            "{save}"
        );
    }
    assert_unchanged(&sandbox, &head);
}
