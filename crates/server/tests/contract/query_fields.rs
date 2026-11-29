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

/// The longest line the refusal of a made-up name may be: the words, a name cut after 40 printed
/// characters, its `...` and the quotes.
const LONGEST_REFUSAL: usize = 80;

/// catches: an operation of the contract, whatever its tag, answering or writing as if a query
/// it does not accept were fine: a compose, description, template or resolution stored with
/// `&evil=1` on its address, or a reply that echoes a value, a backtick or a name of any length.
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
/// given twice and without its query, is refused as `bad-request`; the home (with its projects
/// and registry) and the library are as they were.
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
    assert!(message.len() <= LONGEST_REFUSAL, "{}", call.operation);
}

fn assert_repeated_refused(served: &ServedMachine, call: &Call) {
    if let Some(field) = first_declared(call) {
        let message = refusal_of(served, call, &query_with(call, field));
        let expected = "a query parameter is given twice";
        assert_eq!(message, expected, "{}", call.operation);
    }
}

/// A call without its query is refused naming the field it needs, quoted; an operation that
/// declares none has no field to leave out.
fn assert_missing_refused(served: &ServedMachine, call: &Call) {
    if let Some(field) = first_declared(call) {
        let name = field.split('=').next().expect("a name");
        let message = refusal_of(served, call, call.target.split('?').next().expect("a path"));
        let expected = format!("missing query parameter \"{name}\"");
        assert_eq!(message, expected, "{}", call.operation);
    }
}

/// catches: the server and the contract wording an undeclared parameter differently, so the
/// example a client reads is not what the server says.
#[test]
fn an_undeclared_parameter_is_refused_in_the_words_of_the_contracts_example() {
    let served = ServedMachine::start();
    let call = &library_calls(&served)[0];

    let message = refusal_of(&served, call, &query_with(call, "evil=1"));

    assert_eq!(message, contract().undeclared_parameter_message());
}

/// The call's path and query with `extra` added to the query.
fn query_with(call: &Call, extra: &str) -> String {
    let joint = if call.target.contains('?') { '&' } else { '?' };
    format!("{}{joint}{extra}", call.target)
}

/// The message of the refusal of `call` sent to `target`, its path and query. The reply must be
/// a `400` the contract lists, in one line.
fn refusal_of(served: &ServedMachine, call: &Call, target: &str) -> String {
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
    let message = refused["message"].as_str().expect("a message").to_string();
    assert!(!message.contains('\n'), "{}: {message}", call.operation);
    message
}

/// The call's first declared field as its query sends it (`name=rust`); none for an operation
/// that declares none.
fn first_declared(call: &Call) -> Option<&str> {
    let (_, query) = call.target.split_once('?')?;
    query.split('&').next()
}
