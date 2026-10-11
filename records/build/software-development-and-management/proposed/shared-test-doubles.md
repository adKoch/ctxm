---
id:
title: Test doubles of the ports are private to the module that first needed them
status: proposed
requirement: REQ-001
release: 0.1
milestone:
branch:
depends_on: []
scope: [crates/core/src/history/tests/**, crates/core/src/library/tests/**, crates/core/src/apply/tests/mod.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-014 worker]
approved_by:
---
## Goal
`MemoryProject` (`history/tests/memory_files.rs`) and `MemoryStore` (`library/tests/memory_store.rs`) are reachable
only from inside `history` and `library`, because their test modules are private. The apply tests (TSK-014) need
both, so `apply/tests/mod.rs` loads the same files a second time with `#[path]` and allows `clippy::duplicate_mod`
and `dead_code`. Each further module that plans against the ports (status TSK-030, update TSK-015) would repeat it.
The doubles should be shared test support that any core test module can use, with no lint allowance.

## Acceptance criteria
```gherkin
Scenario: a core test module uses the port doubles
  Given a test module outside history and library
  When it uses MemoryProject and MemoryStore
  Then it needs no #[path] include and no clippy or dead-code allowance, and test support stays out of product code
```

## Constraints
- Behaviour unchanged; test support never lives in product code (clean-code rule 10).

## Out of scope
- New helpers on the doubles.
