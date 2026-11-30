//! The fields an operation requires, against the ones it only declares: a read with its required
//! fields alone is answered, and a required field left out is named even when the optional ones
//! are given, as v0.8.0 named it. Nothing is written. The calls: `query_calls.rs`; the other
//! refusals: `query_fields.rs`.

use ctxm_e2e::expected_runs::snapshots;
use ctxm_e2e::served_machine::ServedMachine;

use super::oracle::contract;
use super::query_calls::{library_calls, project_calls, Call};
use super::query_fields::{query_with, refusal_of, without};

/// catches: a read refused as missing a field it does not require, so an optional field must be
/// sent, or a read that writes: each read with its required fields alone gets a reply the contract
/// lists, and no `400` (a draft read may still answer that the project has no draft); the home and
/// the library are as they were. A write is not sent: it would store.
#[test]
fn a_read_with_its_required_fields_alone_is_answered_and_writes_nothing() {
    let served = ServedMachine::start();
    let sandbox = &served.machine.sandbox;
    let before = snapshots(sandbox, sandbox.home());

    for call in every_call(&served)
        .iter()
        .filter(|call| call.method == "GET")
    {
        let reply = served.server.get(&call.target);
        assert_ne!(reply.status, 400, "{}: {}", call.target, reply.text());
        contract().check(call.operation, &reply);
    }

    assert_eq!(snapshots(sandbox, sandbox.home()), before, "a read wrote");
}

/// catches: a required field left out beside a given optional one (`/templates/detail?version=1`,
/// `/projects/diff?file=a`) refused as a value the operation cannot read, because the check that
/// names it reads the optional value by other rules than the query's reader; or a refusal that
/// writes.
#[test]
fn a_required_field_left_out_is_named_beside_the_optional_ones_and_nothing_is_written() {
    let served = ServedMachine::start();
    let sandbox = &served.machine.sandbox;
    let before = snapshots(sandbox, sandbox.home());

    for call in every_call(&served) {
        assert_named_beside_the_optional_ones(&served, &call);
    }

    assert_eq!(
        snapshots(sandbox, sandbox.home()),
        before,
        "a refusal wrote"
    );
}

/// Each required field of `call`, left out with every optional field given (`1`, which each
/// optional field reads today), is refused naming it.
fn assert_named_beside_the_optional_ones(served: &ServedMachine, call: &Call) {
    let optional = contract().optional_query_parameters(call.operation);
    if optional.is_empty() {
        return;
    }
    let given: Vec<String> = optional.iter().map(|field| format!("{field}=1")).collect();
    for name in contract().required_query_parameters(call.operation) {
        let target = query_with(&without(call, &name), &given.join("&"));
        let message = refusal_of(served, call, &target);
        let expected = format!("missing query parameter \"{name}\"");
        assert_eq!(message, expected, "{target}");
    }
}

fn every_call(served: &ServedMachine) -> Vec<Call> {
    let mut calls = library_calls(served);
    calls.extend(project_calls(served));
    calls
}
