//! A query an operation's contract entry does not accept is outside input the operation must
//! refuse, not ignore (network-security rules 1, 3 and 13): every operation of the contract
//! answers `400 bad-request` in one line, in the stub's words, never showing a value. An
//! undeclared field is named quoted, escaped and cut; one given twice, or a required one left out,
//! is refused too. Nothing is written to the home, its projects or the library. The calls:
//! `query_calls.rs`.

use std::collections::BTreeSet;

use ctxm_core::library::escaped;
use ctxm_e2e::expected_runs::snapshots;
use ctxm_e2e::served_machine::ServedMachine;
use serde_json::Value;

use super::oracle::contract;
use super::query_calls::{library_calls, project_calls, Call};

/// A field no operation declares, as a query sends it, and its name decoded: the reviewer's
/// `evil`, then markup, a quote, a backtick and an escape character, which the refusal must show
/// escaped inside its quotes.
const FIELDS: [(&str, &str); 2] = [
    ("evil=1", "evil"),
    ("ev%3Cb%3E%22il%60%1B=kept-out", "ev<b>\"il`\u{1b}"),
];

/// What no refusal may hold: a field's value, and the escape character unescaped.
const NEVER_SHOWN: [&str; 2] = ["kept-out", "\u{1b}"];

/// catches: an operation of the contract, whatever its tag, answering or writing as if a query
/// it does not accept were fine: a compose, description, template or resolution stored with
/// `&evil=1` on its address, a field given twice or a required field left out; or a reply that
/// echoes a value, a backtick or a name of any length, or names the wrong field as missing.
#[test]
fn every_operation_refuses_a_query_it_does_not_accept_and_writes_nothing() {
    let served = ServedMachine::start();
    let mut calls = library_calls(&served);
    calls.extend(project_calls(&served));

    assert_every_operation_called(&calls);
    assert_each_refused(&served, &calls);
}

/// The calls are every operation of the contract, so an operation added later joins them.
fn assert_every_operation_called(calls: &[Call]) {
    let called: BTreeSet<String> = calls.iter().map(|call| call.operation.into()).collect();
    let declared: BTreeSet<String> = contract().operation_ids().into_iter().collect();
    assert_eq!(called, declared, "the operations the calls cover");
}

/// Every call, with each of `FIELDS` and a very long name added, with its first declared field
/// given twice and without each field it requires, is refused as `bad-request`; the home (with its
/// projects and registry) and the library are as they were.
fn assert_each_refused(served: &ServedMachine, calls: &[Call]) {
    let sandbox = &served.machine.sandbox;
    let before = snapshots(sandbox, sandbox.home());
    for call in calls {
        assert_undeclared_refused(served, call);
        assert_repeated_refused(served, call);
        assert_missing_refused(served, call);
    }
    let after = snapshots(sandbox, sandbox.home());
    assert_eq!(after, before, "a refusal wrote");
}

fn assert_undeclared_refused(served: &ServedMachine, call: &Call) {
    for (field, name) in FIELDS {
        let message = refusal_of(served, call, &query_with(call, field));
        let expected = format!("unknown query parameter \"{}\"", escaped(name));
        assert_eq!(message, expected, "{}", call.operation);
        for kept_out in NEVER_SHOWN {
            assert!(!message.contains(kept_out), "{}: {message}", call.operation);
        }
    }
    let long = format!("{}=1", "n".repeat(10_000));
    let message = refusal_of(served, call, &query_with(call, &long));
    let expected = format!("unknown query parameter \"{}...\"", "n".repeat(40));
    assert_eq!(message, expected, "{}", call.operation);
}

fn assert_repeated_refused(served: &ServedMachine, call: &Call) {
    if let Some(field) = sent_fields(call).first() {
        let message = refusal_of(served, call, &query_with(call, field));
        let expected = "a query parameter is given twice";
        assert_eq!(message, expected, "{}", call.operation);
    }
}

/// Each field the contract requires, left out alone, is refused naming it, quoted. The call sends
/// exactly its required fields, so no optional field is ever sent where one is required.
fn assert_missing_refused(served: &ServedMachine, call: &Call) {
    let required = required_fields(call);
    let sent: BTreeSet<String> = sent_fields(call)
        .iter()
        .map(|field| name_of(field))
        .collect();
    assert_eq!(
        sent, required,
        "{}: the fields the call sends",
        call.operation
    );
    for name in &required {
        let message = refusal_of(served, call, &without(call, name));
        let expected = format!("missing query parameter \"{name}\"");
        assert_eq!(message, expected, "{}", call.operation);
    }
}

/// catches: a read refused as missing a field it does not require, so an optional field must be
/// sent: each read with its required fields alone gets a reply the contract lists, and no `400` (a
/// draft read may still answer that the project has no draft). A write is not sent: it would store.
#[test]
fn a_read_with_its_required_fields_alone_is_answered() {
    let served = ServedMachine::start();
    let mut calls = library_calls(&served);
    calls.extend(project_calls(&served));

    for call in calls.iter().filter(|call| call.method == "GET") {
        let reply = served.server.get(&call.target);
        assert_ne!(reply.status, 400, "{}: {}", call.target, reply.text());
        contract().check(call.operation, &reply);
    }
}

/// catches: the server and the contract wording an undeclared parameter differently, in its
/// message, its word or its `cli`, so the example a client reads is not what the server says.
#[test]
fn an_undeclared_parameter_is_refused_as_the_contracts_example_is() {
    let served = ServedMachine::start();
    let call = &library_calls(&served)[0];

    let refused = refused_body(&served, call, &query_with(call, "evil=1"));

    assert_eq!(
        refused,
        contract().bad_request_example("undeclaredParameter")
    );
}

/// The names the contract marks required for the call's operation.
fn required_fields(call: &Call) -> BTreeSet<String> {
    contract()
        .required_query_parameters(call.operation)
        .into_iter()
        .collect()
}

/// The call's path and query with `extra` added to the query.
fn query_with(call: &Call, extra: &str) -> String {
    let joint = if call.target.contains('?') { '&' } else { '?' };
    format!("{}{joint}{extra}", call.target)
}

/// The call's path and query with the field `name` left out.
fn without(call: &Call, name: &str) -> String {
    let path = call.target.split('?').next().expect("a path");
    let kept: Vec<&str> = sent_fields(call)
        .into_iter()
        .filter(|field| name_of(field) != name)
        .collect();
    if kept.is_empty() {
        path.to_string()
    } else {
        format!("{path}?{}", kept.join("&"))
    }
}

/// The message of the refusal of `call` sent to `target`, its path and query.
fn refusal_of(served: &ServedMachine, call: &Call, target: &str) -> String {
    let refused = refused_body(served, call, target);
    refused["message"].as_str().expect("a message").to_string()
}

/// The body of the refusal of `call` sent to `target`, which must be a `400 bad-request` the
/// contract lists, its message one line.
fn refused_body(served: &ServedMachine, call: &Call, target: &str) -> Value {
    let request = served
        .server
        .request(call.method, &format!("/api/v1{target}"));
    let request = match &call.body {
        Some(body) => request.json(&body.to_string()),
        None => request,
    };
    let reply = served.server.send(request);
    assert_eq!(reply.status, 400, "{target}: {}", reply.text());
    let refused: Value = contract().check(call.operation, &reply);
    assert_eq!(refused["error"], "bad-request", "{}", call.operation);
    let message = refused["message"].as_str().expect("a message");
    assert!(!message.contains('\n'), "{}: {message}", call.operation);
    refused
}

/// The call's query fields as it sends them (`name=rust`); none for a call without a query.
fn sent_fields(call: &Call) -> Vec<&str> {
    match call.target.split_once('?') {
        Some((_, query)) => query.split('&').collect(),
        None => Vec::new(),
    }
}

fn name_of(field: &str) -> String {
    field.split('=').next().expect("a name").to_string()
}
