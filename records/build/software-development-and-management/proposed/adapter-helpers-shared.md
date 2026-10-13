---
id: TSK-nnn
title: One home for the review helpers the CLI and the server both need
status: proposed
requirement: REQ-001
release: 0.1
milestone: <n>
branch:
depends_on: [TSK-018]
scope: [crates/core/src/**, crates/cli/src/porcelain/words.rs, crates/cli/src/commands/apply/question.rs, crates/cli/src/commands/apply.rs, crates/cli/src/commands/update/planner.rs, crates/server/src/api/**, wiki/pages/server/local-server.md, wiki/pages/cli/porcelain.md]
wiki: []
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-018 worker]
approved_by:
---
## Must read

## Goal
The CLI is a binary crate, so the local server (TSK-018) could not reuse a few pure helpers it keeps and repeats
them, each naming its twin: the fixed words of change kinds, code marks and warnings
(`crates/cli/src/porcelain/words.rs`, `crates/server/src/api/words.rs`), a change's diff with `/dev/null` for an
absent side (`crates/cli/src/commands/apply/question.rs` `file_diff`, `crates/server/src/api/sides.rs`), the project
built-ins `project.name`/`project.path` and the "update is up to date" test (`commands/apply.rs`,
`commands/update/planner.rs`, `crates/server/src/api/incoming.rs`). A word or rule changed in one place and not the
other makes the web UI and the CLI disagree, which REQ-001 section 6 and the contract (`docs/api/README.md`: "the UI
and the CLI cannot disagree") rule out. The outcome wanted: each of these exists once, used by both adapters.

## Acceptance criteria
```gherkin
Scenario: one source for the review's words and diffs
  Given the CLI and the local server
  When either names a change kind, a code mark or a warning, diffs a planned change, or decides an update is up to date
  Then both use the same code for it, and the CLI's and the server's outputs are unchanged
```

## Constraints
- Behaviour unchanged: porcelain records, diff lines and API replies stay byte for byte the same.
- The core stays free of adapter concerns (ADR-002).

## Out of scope
- Anything else in either adapter.

## Testing notes
The existing CLI end-to-end tests and the server's contract tests (`crates/server/tests/contract/`) pass unchanged.

## Release notes
No user-visible change.

## Log
