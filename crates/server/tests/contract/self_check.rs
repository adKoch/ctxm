//! The contract check itself refuses what the contract does not describe, so a passing reply
//! means something.

use std::panic::catch_unwind;

use ctxm_e2e::server_sandbox::Reply;

use super::oracle::contract;

fn reply(status: u16, body: &str) -> Reply {
    Reply {
        status,
        headers: Vec::new(),
        body: body.as_bytes().to_vec(),
    }
}

fn is_refused(operation: &str, reply: Reply) -> bool {
    catch_unwind(|| contract().check(operation, &reply)).is_err()
}

#[test]
fn the_check_accepts_a_body_the_contract_describes() {
    let library = r#"{"origin":"default","path":{"raw":"/l","shown":"/l"},"commit":"0123456789abcdef0123456789abcdef01234567"}"#;
    assert!(!is_refused("getLibrary", reply(200, library)));
}

#[test]
fn the_check_refuses_a_missing_field_an_extra_field_a_wrong_word_and_a_short_commit() {
    let cases = [
        r#"{"origin":"default","path":{"raw":"/l","shown":"/l"}}"#,
        r#"{"origin":"default","path":{"raw":"/l","shown":"/l"},"commit":"0123456789abcdef0123456789abcdef01234567","extra":1}"#,
        r#"{"origin":"nowhere","path":{"raw":"/l","shown":"/l"},"commit":"0123456789abcdef0123456789abcdef01234567"}"#,
        r#"{"origin":"default","path":{"raw":"/l","shown":"/l"},"commit":"c0ffee1"}"#,
    ];
    for body in cases {
        assert!(is_refused("getLibrary", reply(200, body)), "{body}");
    }
}

#[test]
fn the_check_refuses_a_status_the_operation_does_not_list() {
    let error = r#"{"error":"forbidden","message":"m","cli":{"code":1,"meaning":"error"}}"#;
    assert!(is_refused("getLibrary", reply(418, error)));
}

/// catches: the schema check accepts any text where the contract says `Version`, so a reply with a
/// malformed version, or a commit in its place, passes the contract tests.
#[test]
fn the_check_refuses_a_version_outside_the_grammar() {
    let versions = |version: &str| {
        let release = format!(
            r#"{{"version":"{version}","commit":"0123456789abcdef0123456789abcdef01234567","releasedAt":1}}"#
        );
        format!(r#"{{"template":{{"raw":"a","shown":"a"}},"versions":[{release}]}}"#)
    };
    assert!(!is_refused(
        "listTemplateVersions",
        reply(200, &versions("2.1-b"))
    ));
    for refused in ["2.01", "2.0-a.lock", "0123456789abcdef", "2.0@1"] {
        assert!(
            is_refused("listTemplateVersions", reply(200, &versions(refused))),
            "{refused}"
        );
    }
}

/// A `getIncoming` reply whose plan changes nothing, with `clashes` as given.
fn incoming_with(clashes: &str) -> Reply {
    let label = r#"{"raw":"a","shown":"a"}"#;
    let commit = "0123456789abcdef0123456789abcdef01234567";
    let plan = format!(
        r#""source":"local","fromCommit":"{commit}","toCommit":"{commit}","upToDate":true,"planId":"{commit}{}","codeRunningChanges":0,"conflictedFiles":0,"files":[],"lines":[]"#,
        &commit[..24]
    );
    let instance = format!(r#"{{"template":{label},"presets":[],"label":{label}}}"#);
    let body = format!(
        r#"{{"project":{label},"template":{label},"templates":[{label}],"instances":[{instance}],{plan},"clashes":{clashes}}}"#
    );
    reply(200, &body)
}

/// One clash group between two version pins, with `extra` added to the group, to its replaced
/// pin and to its entry.
fn clash_group([in_group, in_pin, in_entry]: [&str; 3]) -> String {
    let label = r#"{"raw":"a","shown":"a"}"#;
    let pin = |version: &str| format!(r#"{{"kind":"version","version":"{version}""#);
    format!(
        r#"{{"state":"read","groups":[{{"template":{label},"replaced":{}{in_pin}}},"used":{}}},"removedBy":null,"entries":[{{"fragment":{label},"target":{label}{in_entry}}}]{in_group}}}]}}"#,
        pin("2.0"),
        pin("3.0")
    )
}

/// catches: the contract check accepting a plan reply whose unread word carries the store's
/// error text, or a clash with a field, a pin word or a state the contract does not name, or a
/// pin whose fields do not follow its kind, so the server could send any of them unseen.
#[test]
fn the_check_refuses_an_undeclared_field_word_or_state_in_a_plans_clashes() {
    let accepted = [
        r#"{"state":"unread"}"#.to_string(),
        r#"{"state":"read","groups":[]}"#.to_string(),
        clash_group(["", "", ""]),
    ];
    for clashes in accepted {
        assert!(
            !is_refused("getIncoming", incoming_with(&clashes)),
            "{clashes}"
        );
    }
    let refused = [
        r#"{"state":"unread","reason":"cannot open /home/owner/library"}"#.to_string(),
        r#"{"state":"unread","groups":[]}"#.to_string(),
        r#"{"state":"failed"}"#.to_string(),
        r#"{"state":"read"}"#.to_string(),
        r#"[]"#.to_string(),
        clash_group([r#","headline":"h""#, "", ""]),
        clash_group(["", r#","tag":"coding@2.0""#, ""]),
        clash_group(["", "", r#","content":"KEY=1""#]),
        clash_group(["", "", ""]).replace(
            r#""kind":"version","version":"2.0""#,
            r#""kind":"tag","version":"2.0""#,
        ),
        clash_group(["", "", ""]).replace(
            r#""kind":"version","version":"2.0""#,
            r#""kind":"version","version":"2.0","commit":null"#,
        ),
        clash_group(["", "", ""]).replace(
            r#""kind":"version","version":"2.0""#,
            r#""kind":"version""#,
        ),
        clash_group(["", "", ""]).replace(
            r#""kind":"version","version":"2.0""#,
            r#""kind":"now","version":"2.0""#,
        ),
        clash_group(["", "", ""]).replace(
            r#""kind":"version","version":"2.0""#,
            r#""kind":"commit","commit":"3f2c1a9e0b7d4c6f8a1e2b3c4d5e6f708192a3b4","version":"2.0""#,
        ),
    ];
    for clashes in refused {
        assert!(
            is_refused("getIncoming", incoming_with(&clashes)),
            "{clashes}"
        );
    }
}
