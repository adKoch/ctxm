//! A query field an operation's contract entry does not declare is outside input the operation
//! must refuse, not ignore (network-security rules 1, 3 and 13): every operation, one test per
//! tag of the contract, answers it `400 bad-request` in the stub's words, naming the field
//! escaped and its value not at all; a declared field given twice is refused too. Nothing is
//! written to the home, its projects or the library. The calls: `query_calls.rs`.

use std::collections::BTreeSet;

use ctxm_core::library::escaped;
use ctxm_e2e::expected_runs::snapshots;
use ctxm_e2e::served_machine::ServedMachine;
use serde_json::Value;

use super::oracle::contract;
use super::query_calls::{library_calls, project_calls, Call};

/// A field no operation declares, as a query sends it, and its name decoded: the reviewer's
/// `evil`, then markup, a quote and an escape character, which the refusal must show escaped.
const FIELDS: [(&str, &str); 2] = [
    ("evil=1", "evil"),
    ("ev%3Cb%3E%22il%1B=kept-out", "ev<b>\"il\u{1b}"),
];

/// What no refusal may hold: a field's value, and the escape character unescaped.
const NEVER_SHOWN: [&str; 2] = ["kept-out", "\u{1b}"];

/// catches: an operation of the library tag answering, or writing, as if an undeclared query
/// field were absent: a compose, description or template stored with `&evil=1` on its address.
#[test]
fn every_library_operation_refuses_a_query_field_it_does_not_declare_and_writes_nothing() {
    let served = ServedMachine::start();
    let calls = library_calls(&served);

    assert_every_operation_tagged("library", &calls);
    assert_each_refused(&served, &calls);
}

/// catches: an operation of the projects tag answering, or writing, as if an undeclared query
/// field were absent: a reviewed resolution written with `&evil=1` on its address.
#[test]
fn every_project_operation_refuses_a_query_field_it_does_not_declare_and_writes_nothing() {
    let served = ServedMachine::start();
    let calls = project_calls(&served);

    assert_every_operation_tagged("projects", &calls);
    assert_each_refused(&served, &calls);
}

/// The calls are the contract's operations of `tag`, so an operation added later joins them.
fn assert_every_operation_tagged(tag: &str, calls: &[Call]) {
    let called: BTreeSet<String> = calls.iter().map(|call| call.operation.into()).collect();
    let tagged: BTreeSet<String> = contract().operations_tagged(tag).into_iter().collect();
    assert_eq!(called, tagged, "the operations tagged {tag}");
}

/// Every call, with each of `FIELDS` added and with its first declared field given twice, is
/// refused as `bad-request` in the stub's words, and the home (with its projects and registry)
/// and the library are as they were.
fn assert_each_refused(served: &ServedMachine, calls: &[Call]) {
    let sandbox = &served.machine.sandbox;
    let before = snapshots(sandbox, sandbox.home());
    for call in calls {
        for (field, name) in FIELDS {
            let refused = refusal_of(served, call, field);
            assert_eq!(refused["error"], "bad-request", "{}", call.target);
            assert_named_escaped(&refused, name, &call.target);
        }
        if let Some(field) = first_declared(call) {
            let refused = refusal_of(served, call, field);
            assert_eq!(refused["error"], "bad-request", "{}", call.target);
            assert_eq!(refused["message"], "a query parameter is given twice");
        }
    }
    let after = snapshots(sandbox, sandbox.home());
    assert_eq!(after, before, "a refusal wrote");
}

/// The body of the reply to `call` with `field` added, which the contract must list as a `400`.
fn refusal_of(served: &ServedMachine, call: &Call, field: &str) -> Value {
    let joint = if call.target.contains('?') { '&' } else { '?' };
    let target = format!("/api/v1{}{joint}{field}", call.target);
    let request = served.server.request(call.method, &target);
    let request = match &call.body {
        Some(body) => request.json(&body.to_string()),
        None => request,
    };
    let reply = served.server.send(request);
    assert_eq!(reply.status, 400, "{target}: {}", reply.text());
    contract().check(call.operation, &reply)
}

fn assert_named_escaped(refused: &Value, name: &str, target: &str) {
    let message = refused["message"].as_str().expect("a message");
    let expected = format!("unknown query parameter `{}`", escaped(name));
    assert_eq!(message, expected, "{target}");
    for kept_out in NEVER_SHOWN {
        assert!(!message.contains(kept_out), "{target}: {message}");
    }
}

/// The call's first declared field as its query sends it (`name=rust`); none for an operation
/// that declares none.
fn first_declared(call: &Call) -> Option<&str> {
    let (_, query) = call.target.split_once('?')?;
    query.split('&').next()
}
