---
covers: [tests/e2e/src/release_tags.rs, tests/e2e/src/released_templates.rs, tests/e2e/src/release_writing.rs, tests/e2e/src/legacy_sandbox.rs, tests/e2e/src/lock_pins.rs, tests/e2e/src/draft_sandbox.rs, tests/e2e/src/expected_runs.rs]
reviewed: 2026-11-28
---
# Fixtures with releases, locks and drafts

Libraries with releases, projects with pins, drafts and own parts.

- Libraries with releases, and a project locked by 0.7 (REQ-010): `release_tags`,
  `released_templates`, `release_writing`, `legacy_sandbox`: `../library-probes/release-fixtures.md`.
- A project with a draft or an applied own part (REQ-011): `draft_sandbox::drafted_rules()`,
  `applied_own_part_reading_a_default()`, `own_part_locked_by_0_7()` (its lock as 0.7 wrote it). The draft tests run
  them with `expected_runs::ok(&sandbox, args)` (empty stdin, exit 0) and `refused` (exit 1, project unchanged); the update pin tests use
  `agreed` (answers `y`, exit 0) and `refused_despite_yes` (a Yes ready, exit 1, the reason in stderr, the whole home
  unchanged). Both refusals also compare the sandbox's library, which sits outside the home (`expected_runs::snapshots`).
