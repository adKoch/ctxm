---
id:
title: The e2e CLI sandbox is compiled once per test file through a `#[path]` include
status: proposed
requirement: REQ-001
release: 0.1
milestone:
branch:
depends_on: [TSK-033]
scope: [tests/e2e/tests/cli_support.rs, tests/e2e/tests/cli_*.rs, tests/e2e/src/**, wiki/pages/testing/e2e.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-033 worker]
approved_by:
---
## Goal
Every CLI e2e test file (`cli_status.rs`, `cli_diff.rs`, `cli_library.rs`, `cli_paths.rs`, `cli_output_errors.rs`,
`cli_templates.rs`, and the `apply` tests to come) loads `tests/e2e/tests/cli_support.rs` with
`#[path = "cli_support.rs"] mod support;`, and that file allows `dead_code` crate-wide for it ("each including test
file uses a part"). This is the pattern TSK-033 removed for the core's port doubles and the managed-project builder:
a second compiled copy per file and a lint allowance that hides helpers nobody uses any more. The shared e2e library
(`tests/e2e/src/`, `ctxm_e2e::...`) already holds the other fixtures. TSK-033's scope covered only the status and
diff tests, so the sandbox stayed where it is.

The outcome wanted: the CLI e2e tests use one shared sandbox with no `#[path]` include and no lint allowance.

## Acceptance criteria
```gherkin
Scenario: the CLI e2e tests share one sandbox
  Given the CLI e2e test files
  When they run the real binary in a throwaway home
  Then they use one shared sandbox with no `#[path]` include and no lint allowance, and every test asserts what it
    asserted before
```

## Constraints
- Correction: no behaviour change; the test count and assertions are unchanged.
