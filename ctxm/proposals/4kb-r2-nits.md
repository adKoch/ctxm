# 4kb-r2-nits

Proposed by: inspector, task REQ-010-4Kb-server-followups (inspection r2). Three nits, nothing blocking; quoted verbatim.

## Findings
1. **The `catches:` line does not name what the fix added to the test.** (nit) `crates/server/tests/contract/query_fields.rs:29-40,109-118`. `every_operation_refuses_a_query_it_does_not_accept_and_writes_nothing` now also checks each required field left out alone and that a read with its required fields is not a 400. Its `catches:` line names neither break, and a read that must be answered sits inside a test named for refusals.
2. **The stub reads only an inline `enum` and falls back to `new`.** (nit) `web/stub/examples.ts:131-137` and `web/stub/contract.ts:110-114`. A parameter whose `enum` sits behind a `$ref`, or a third `save` word added to the contract, is not refused by `queryRefusal`; `#check` then treats anything but `edit` as `new`. Only the three values of the web test would notice.
3. **`Contract::query_parameters` returns `(String, bool)` for one caller.** (nit) `crates/server/tests/contract/oracle.rs:90-100`. The bool's meaning is positional, and the only use (`query_fields.rs:136-140`) filters on it and drops it (clean-code 14 and 15).

Findings 4, 6, 11 and the rest of 10 from r1 stay as the proposals main recorded; I do not re-report them.

