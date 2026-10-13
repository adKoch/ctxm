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
