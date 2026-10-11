# Verification: two tiers (owner rule, 2026-10-11, adopted from gamedev playground)

Run the tier your role and moment call for, never more by habit.

| Tier | What it is | Who runs it, when |
|---|---|---|
| **minimal** | build, lint, format check, unit tests and golden vectors, the wiki check when a page changed | the worker, on every change; the reviewer, once per review (`scripts/check.sh`) |
| **full** | minimal + end-to-end tests of the CLI, server and web UI | the tester, at each milestone and at the release end |

## Rules
1. A task merges after review PASS. It is tested at the next milestone, not on its own.
2. A worker runs only the minimal tier. One e2e test to understand a failure is fine.
3. A milestone test runs the full tier plus tests for the milestone's scenarios; defects become fix tasks.
4. Final testing starts with a scope review: the tester deletes tests the release made redundant (each with what
   still covers its behaviour), merges overlapping ones and speeds up slow ones.
5. Testing that runs longer than the implementation it covers goes to the owner.
6. By default no check run takes over 5 minutes. Keep setups fast: shared fixtures, temporary projects, no run
   repeated without a reason.
