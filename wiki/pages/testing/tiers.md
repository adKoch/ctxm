---
covers: [scripts/check.sh, scripts/test.sh, .claude/rules/verification.md]
reviewed: 2026-10-11
---
# Verification tiers

Source: `.claude/rules/verification.md` (read it; it is the authority).

| Tier | Contents | Who, when |
|---|---|---|
| minimal | build, lint, format, unit tests, golden vectors, wiki check | worker each change; reviewer once |
| full | minimal plus end-to-end tests of CLI, server and web UI | tester at each milestone and the release end |

- The minimal tier is `scripts/check.sh`.
- A task merges after review PASS and is tested at the next milestone.
- A worker runs only the minimal tier; one e2e test to understand a failure is fine.
- A check run should stay under 5 minutes: shared fixtures, temporary projects, no repeated runs.
- Final testing starts with a scope review of existing tests.

Rules for tiers are owner rules in `.claude/rules/verification.md`; they are not repeated as rule lines here.

See `e2e.md`, `../development/scripts.md`.
