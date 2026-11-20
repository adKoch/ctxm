---
id: REQ-012
title: Tooling the templates' rules expect - a dependency audit, a time budget for the checks, Chromium from the flake
status: approved
owner: adam koc
approved_by: adam koc (chat, 2026-11-20 — "All those approved. Let's begin")
release: 0.8
source: ctxm/discussions/2026-11-20-migration-and-0-8.md; librarian seed batch gaps (2026-11-20);
  ctxm/proposals/audit-and-check-budget.md
---
# REQ-012: tooling for the templates' rules

## Goal
The rules ctxm now runs under can be followed as written: a review can run the dependency audit, no check runs past
its time budget unnoticed, and every tool comes from the flake.

## Requirements
1. **Dependency audit.** A script audits the Rust and npm dependencies against known vulnerabilities, as the review
   step of `.claude/rules/network-security.md` rule 12 expects; a known-vulnerable dependency fails it. How it gets
   the advisory data (offline cache, or one fetch the owner allows) is decided with the owner.
2. **Time budget.** The project's scripts run within a time budget (5 minutes by default, `.claude/rules/nix.md` rule
   7); a script over its budget stops what it started and says which budget it hit. `scripts/check.sh` reports how
   long each step took.
3. **Chromium from the flake.** The real-browser check uses a browser from the flake instead of `google-chrome` on the
   host (`.claude/rules/nix.md` rule 1), on the platforms the flake supports.

## Acceptance
```gherkin
Scenario: the audit finds a vulnerable dependency
  Given the lock pins a crate or npm package with a known advisory
  When the audit script runs
  Then it fails and names the package, its version and the advisory

Scenario: a step over its budget
  Given a check step that runs longer than its budget
  When scripts/check.sh runs
  Then the step is stopped with everything it started, and the output names the step and the budget

Scenario: the browser check needs nothing on the host
  Given a host with Nix and no Chrome
  When the real-browser check runs
  Then it runs with the flake's browser
```

## Out of scope
- Check groups, per-group budgets and selection by changed files (the coding outline's; later).
- Test tags and a failure history (out of scope for now, owner 2026-11-20).

## Notes on feel and risk
- Every new tool or version in the flake is the owner's decision (nix rule 3): the plan lists them for approval.
- The audit must not make the minimal check depend on the network by surprise.

## Decisions (owner, 2026-11-20)
- `scripts/install.sh` has no time budget: "Keep it an exception" (it runs outside the dev shell; a cold first
  `nix build` may take longer than 300 s). Requirement 2 and the final test's "every script within its budget" cover
  the other scripts. Documented in `docs/scripts.md` and the wiki's script-budgets page.
