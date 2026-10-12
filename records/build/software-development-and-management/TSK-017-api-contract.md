---
id: TSK-017
title: API contract (OpenAPI) for the local server and the web UI
status: completed
requirement: REQ-001
release: 0.1
milestone: 4
branch: task/TSK-017-api-contract
depends_on: [TSK-036, TSK-045]
scope: [docs/api/** (new), scripts/check-api.sh (new) and its line in scripts/check.sh, flake.nix and flake.lock (a validator only, ADR-012), docs/scripts.md, wiki/pages/server/**, wiki/pages/web-ui/**, wiki/pages/security/README.md]
wiki:
  - wiki/pages/architecture/modes.md   # local vs hosted: which rules bind the local server (ADR-002, ADR-008)
  - wiki/pages/core/history/resolve.md   # the resolve operation: what blocks it, what it writes, exit codes
  - wiki/pages/core/history/plans/apply-plan.md   # plan, change kinds, marks, warnings an apply returns
  - wiki/pages/core/history/plans/update-plan.md   # update and incoming-change plans, conflicts, identifiers
  - wiki/pages/core/history/plans/unapply-plan.md   # unapply plan and kept reasons (for the CLI-only decision)
  - wiki/pages/core/library/joining.md   # join by link or copy: what a compose request holds
  - wiki/pages/core/library/flattening.md   # the flattened template a preview returns
  - wiki/pages/core/library/templates.md   # template and fragment shapes the browse operations list
  - wiki/pages/core/history/registry.md   # registered projects the project operations list
  - wiki/pages/cli/apply-command.md   # review, question and --yes: the flow the web UI must not skip
  - wiki/pages/cli/update-command.md   # update and diff --incoming: the review shared with apply
  - wiki/pages/cli/update-all-command.md   # update --all, for the CLI-only decision
  - wiki/pages/architecture/ports-and-adapters.md   # the core functions each operation maps to
  - wiki/pages/development/scripts.md   # where a new check script is listed
  - wiki/pages/core/formats/conflict-markers.md   # the markers a conflict shows in the merge view
  - wiki/pages/server/README.md   # planned server page this task rewrites
  - wiki/pages/web-ui/README.md   # planned UI page this task rewrites
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 4: "TSK-017 API contract (OpenAPI) … reviewed before the server and UI tasks start"; ADR-002, ADR-008)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/cli/porcelain.md   # closest model: the CLI's records and fixed words the schemas reuse
- wiki/pages/core/history/status-and-diff.md   # file states, the diff, and which content is escaped (ADR-014 section 4)

[worker, reviewer]
- wiki/pages/cli/output-and-exit-codes.md   # exit-code meanings and the escaping rule the contract states per field
- wiki/pages/security/README.md   # review and code-risk rules the security section builds on (page in scope)

## Goal
One written contract says exactly what the local server offers the web UI — browse the library, compose templates
(join by link or copy), preview a template, show a registered project's status, diffs and incoming changes, and resolve
a conflict — so the server (TSK-018) and the UI (TSK-019, TSK-020) can be built in parallel against it and stay in
step with what the CLI does (REQ-001 §4.8, §6).

## Acceptance criteria
```gherkin
Scenario: every web UI need has an operation
  Given REQ-001 §4.8 (browse, compose, preview, status/diff, merge and resolve) and §6 (the web UI shows the same
    status and resolves a conflict the CLI then sees as resolved)
  When the contract is read
  Then each need maps to named operations with request and response schemas, error responses and examples, and the
    schemas reuse the CLI's words (file states, change kinds, marks, warnings, kept reasons, exit-code meanings)

Scenario: the contract is checked
  Given `docs/api/openapi.yaml`
  When `scripts/check.sh` runs
  Then a step validates it as OpenAPI 3.x and fails on an invalid document

Scenario: the local server is safe to run
  Given the server runs on the user's machine and can write project files
  When the contract's security section is read
  Then it binds to localhost only (ADR-008) and states how a request from another web page or origin is refused
    (for example a per-start token and Origin/Host checks), and that nothing that can run code is written without the
    review the CLI shows

Scenario: what the web UI cannot do in 0.1 is explicit
  Given apply, update, unapply and update --all
  When the contract is read
  Then it says which of them the 0.1 web UI offers and which stay CLI-only, with the reason
```

## Constraints
- A contract task: no server or UI code. The contract follows the core's models as built (status, diff, plans,
  identifiers, conflicts) and names the core function each operation maps to.
- Template and file text in responses keeps the CLI's escaping rule visible to the UI (ADR-014 §4): the contract says
  which fields carry raw text and which carry escaped text.
- Dependencies (a validator in the flake) per ADR-012.

## Out of scope
- The hosted server, authentication of remote users and sync (later releases).

## Testing notes
Read the contract against REQ-001 §4.8 and §6 and against the CLI's documented behaviour (`docs/cli.md`); validate
the document with the new check.

## Release notes
(internal) The local server's API is written down before it is built.

## Log
- 2026-10-12: created by the Leader from the milestone 4 outline. Milestone 4, wave 1 (contract: reviewed before
  TSK-018..020 start). Leader reading of ADR-008 decision 3: "web conflict resolutions are proposals" is for the hosted
  server; the local server may write the resolution (REQ-001 §6).
- 2026-10-12: librarian batch 99133ae set `wiki:` and Must read (flag: 4 areas, contract only — accepted). Dispatched to worker (worktree), milestone 4 wave 1.
- 2026-10-12: submission c4dc047 on task/TSK-017-api-contract (13 operations; `Label {raw, shown}`; per-start token
  in the URL fragment, Bearer header, Host/Origin checks, no CORS; writes = compose and a reviewed resolution;
  apply/update/unapply/update --all CLI-only; vacuum-go as validator). Leader: ADR-008 decision 4 (uploads) read as
  the worker does — locally, only managed files and the denylist; secret detection belongs to uploads to a hosted
  server, since local content does not leave the machine. The description lines in wiki/pages/development/scripts.md
  and wiki/pages/README.md (outside scope) are accepted. Worker's lines:
  Wiki: must-read wiki/pages/cli/porcelain.md — classifying fields carry fixed words from a `match` (change, mark, warning, outcome), reused as the contract's enums
  Wiki: must-read wiki/pages/core/history/status-and-diff.md — diff content goes through `escaped_keeping_lines` and `conflicted` wins over the disk state, so `DiffLine` is escaped and the `FileState` enum has `conflicted` first
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — one escaping function `ctxm_core::library::escaped`, and 0/1/2/3 meanings, used for `Label.shown` and `CliExit`
  Wiki: must-read wiki/pages/security/README.md — local server binds to localhost; uploads carry only managed files with a denylist; code-running marks in every diff
  Wiki: read wiki/pages/core/history/resolve.md, plans/apply-plan.md, plans/update-plan.md, plans/unapply-plan.md, core/library/joining.md, flattening.md, templates.md, core/history/registry.md, cli/apply-command.md, update-command.md, update-all-command.md, architecture/modes.md, ports-and-adapters.md, development/scripts.md, core/formats/conflict-markers.md
  Wiki: created wiki/pages/server/api-contract.md, wiki/pages/server/local-security.md
  Wiki: updated wiki/pages/server/README.md, wiki/pages/web-ui/README.md, wiki/pages/security/README.md, wiki/pages/development/scripts.md, wiki/pages/README.md
  Wiki: saved ~15 min (cli/porcelain.md and docs/cli.md gave every fixed word in one place) | cost ~15 min (choosing and probing an OpenAPI validator in the pinned nixpkgs; vacuum's ruleset syntax, where `rule: true` is needed after `extends off`, and its example check being only a warning — both now in server/api-contract.md)
  Dependency: vacuum-go 0.26.5 (nixpkgs `pkgs.vacuum-go`, dev shell only) — validates docs/api/openapi.yaml as OpenAPI 3.x and checks examples against their schemas — alternatives: python3Packages.openapi-spec-validator 0.8.4 (a strict schema validator, but it brings a Python interpreter into the dev shell, 219 MiB closure, 45 store paths, and does not check examples), redocly (brings Node before the UI task), openapi-generator-cli (Java) — one prebuilt Go binary, 44 MiB, MIT license, maintained by pb33f (mostly one maintainer), in the nixpkgs we already pin (flake.lock unchanged), fetched from cache.nixos.org with no build step; not linked into any crate; run with `--remote=false` so it fetches nothing
- 2026-10-12: dispatched to reviewer, review round 1.
- 2026-10-12: review round 1: CHANGES REQUESTED (blocking: `listProjects` maps to a registry that can only list per
  template; a resolution of a missing conflicted file would create it but the review says `modify` and the mode is
  undefined; the denylist's effect on content-carrying read operations is unspecified; non-blocking: which responses
  carry `cli`; CSP and inline styles; the tokened URL and opening a browser; TSK-018's scope needs core changes).
  Reviewer's lines:
  Dependency: vacuum-go 0.26.5 — accepted — dev shell only and not linked into any crate. It comes from the nixpkgs already pinned (flake.lock unchanged, cache.nixos.org binary). MIT; 44.4 MiB closure with 4 store paths (checked with `nix path-info`), against 219 MiB for the Python alternative, which also does not check examples. Run with `--remote=false`, so it fetches nothing. It depends on one main maintainer, but it is only a check tool, easy to swap for another validator, and needs no code changes to replace.
  Wiki: must-read wiki/pages/cli/porcelain.md — classifying fields carry fixed words from a `match` in `porcelain/words.rs`; I compared every enum in the contract with that file.
  Wiki: must-read wiki/pages/core/history/status-and-diff.md — diff content goes through `escaped_keeping_lines` and `conflicted` wins over the disk state; I checked `DiffLine` and the `FileState` description against it.
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — 0/1/2/3 meanings and that `diff` exits 1 naming unreadable files after the others; I checked `CliExit` and getLocalDiff's exit claim.
  Wiki: must-read wiki/pages/security/README.md — rule: web conflict-resolution uploads carry only managed files with a denylist; I checked how each operation applies it (finding 3).
  Wiki: also used wiki/pages/core/history/resolve.md (a missing conflicted file can be resolved; finding 2), wiki/pages/core/history/plans/update-plan.md, wiki/pages/cli/update-command.md (one template per project in 0.1)
  Wiki: missing the registry has no page fact saying it cannot list all projects (only per template); the registry page could say it
  Wiki: saved ~10 min (cli/porcelain.md pointed straight to words.rs) | cost ~5 min (whether the registry can enumerate projects: read crates/core/src/registry/mod.rs)
- 2026-10-12: Leader on note 7: TSK-018 will get the core additions the contract names in its scope when written in
  full. Back to the worker, review round 2/3.
- 2026-10-12: round 2 submission 665956d (core gaps listed incl. listing all projects; resolution `create` with the
  lock's flag; per-operation denylist table with `withheld`; CSP with a style nonce; `ctxm serve` only prints its
  address). Worker's lines:
  Wiki: must-read wiki/pages/cli/porcelain.md — `change` words are a closed `match`, so `create` (an existing apply word) is reused for a re-created file rather than a new word
  Wiki: must-read wiki/pages/core/history/status-and-diff.md — a diff of a missing side uses `/dev/null`, which the resolution's create diff follows
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — exit meanings 0/1/2/3; diff exits 0 for `--incoming`, so `Incoming` carries no `cli`
  Wiki: must-read wiki/pages/security/README.md — uploads carry only managed files and the denylist blocks them, now spelled out per operation
  Wiki: also used wiki/pages/core/history/resolve.md (a missing conflicted file can be resolved), wiki/pages/core/history/registry.md (Registry API)
  Wiki: updated wiki/pages/server/api-contract.md, wiki/pages/server/local-security.md, wiki/pages/web-ui/README.md
  Wiki: saved ~5 min (core/history/registry.md listed `projects(template)` as the only listing)
- 2026-10-12: dispatched to reviewer, review round 2.
- 2026-10-12: review round 2: PASS (nitpick: a broken sentence in `Fragment.content`'s description). Reviewer's lines:
  Wiki: must-read wiki/pages/cli/porcelain.md — change words come from a closed `match`; `create` is an existing apply word, so it is right to reuse it for a re-created file
  Wiki: must-read wiki/pages/core/history/status-and-diff.md — a missing side diffs as `/dev/null`, which the new create diff follows
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — `diff` exits 0 except for unreadable files, so `Incoming` carrying no `cli` is consistent
  Wiki: must-read wiki/pages/security/README.md — uploads carry only managed files and the denylist blocks them; I checked that it is now stated for each operation
  Wiki: also used wiki/pages/core/history/resolve.md (a missing conflicted file can be resolved)
  Wiki: saved ~5 min (my round 1 note agents/reviewer/api-contract-checks.md listed what to recheck)
