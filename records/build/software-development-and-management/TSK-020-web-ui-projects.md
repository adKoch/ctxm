---
id: TSK-020
title: "Web UI: project status and diff, conflict resolution with the merge view"
status: completed
requirement: REQ-001
release: 0.1
milestone: 4
branch: task/TSK-020-web-ui-projects
depends_on: [TSK-018, TSK-019]
scope: [web/**, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/server/local-security.md   # the Security section the views must keep: Bearer token, origin, CSP
  - wiki/pages/server/local-server.md   # what the server does per request (registry, denylist, refusals), to read a refusal right
  - wiki/pages/core/history/resolve.md   # what resolving a conflict writes, so `ctxm status` then sees it resolved
  - wiki/pages/core/history/status-and-diff.md   # the file states and diffs the project views show
  - wiki/pages/core/history/plans/update-plan.md   # what an update would bring (getIncoming), code-running marks
  - wiki/pages/testing/tiers.md   # the web checks in the tiers
  - wiki/pages/testing/e2e.md   # ServedMachine: a conflicted and an updatable project for the browser check
  - wiki/pages/security/README.md   # hostile names and the path rule behind `shown`
  - wiki/pages/glossary/project-terms.md   # terms of managed files, conflict, plan
  - wiki/pages/development/working-in-worktrees.md   # building and running in a task worktree
rounds: { review: 3/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 4; ADR-002, ADR-008)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/structure.md   # closest model: TSK-019's screens, client, stub and tests, which this task extends
- wiki/pages/web-ui/README.md   # what the contract asks of the UI: `shown`, token, resolve flow, withheld content, CSP
- wiki/pages/server/api-contract.md   # the operations behind each project view, and what stays CLI-only

[worker, reviewer]
- wiki/pages/development/web-toolchain.md   # npm conventions, the lock review (ADR-012) for the merge view's dependency

[tester]
- wiki/pages/testing/probes/server-probes.md   # running `ctxm serve` on a temporary home for the browser check

## Goal
In the web UI the user sees every registered project, its applied templates and file states, its local diffs and
what an update would bring, and resolves a conflicted file in CodeMirror's merge view so that `ctxm status` then
sees it as resolved — all through the API contract (docs/api/openapi.yaml; REQ-001 §4.8 and §6, ADR-002, ADR-004,
ADR-008, ADR-014).

## Acceptance criteria
```gherkin
Scenario: projects and their status
  Given registered projects, one missing from disk and one with a conflicted file
  When the user opens the projects view and then a project
  Then every project shows with its path as `shown` text and missing ones marked, and the project shows its applied
    templates and every managed file's state in the contract's words, conflicted files standing out

Scenario: local and incoming diffs, read-only
  Given a project with a local edit and a newer library commit
  When the user opens its local diff and its incoming changes
  Then each shows the diff per file as the contract returns it, code-running changes are marked as the contract
    marks them, withheld files say so instead of showing content, and nothing in these views can write

Scenario: a conflict is resolved in the merge view
  Given a conflicted file
  When the user opens it, edits the result in the merge view, reviews the resolution and confirms
  Then the UI sends `planResolution` with the content, shows its review (with code-running marks) and sends
    `resolveConflict` only after the user confirms that review, with its plan identifier; on success the project's
    status shows the file as no longer conflicted

Scenario: a resolution that can no longer be applied
  Given a reviewed resolution
  When the file, the history or the content changed before confirming, or the server refuses for any other reason
  Then the UI shows the server's refusal by name, writes nothing else, and lets the user review again

Scenario: the project views stay safe
  Given the contract's Security section and hostile names (RLO, ZWSP, NBSP) in paths and file content
  When the project views are used
  Then names and paths use `shown`, file text is never rendered as HTML, the token goes only as the Bearer header,
    no request leaves `/api/v1` on the page's origin, and the merge view works under the page's CSP
```

## Constraints
- The UI is a client of the contract only (ADR-002); the contract is not changed by this task. If it lacks something
  the screens need, that is an Exception.
- Writes from the UI: only `resolveConflict` after a reviewed `planResolution`; apply, update, unapply and update --all
  stay CLI-only in 0.1 (the UI may show the CLI command to run).
- New npm dependencies (for example CodeMirror's merge view) per ADR-012: the reviewer decides, impactful ones go to
  the owner; the lock file pins them and the flake builds without network access beyond its inputs.
- The CSP stays as the contract says. TSK-019 found that CodeMirror sets `style` attributes the CSP blocks; the
  Submission says what this means for the merge view on the page.

## Out of scope
- Server changes (TSK-018 is merged as built); apply, update, unapply over HTTP; editing files other than a conflicted
  one being resolved.

## Testing notes
Unit and component tests against the stub of the contract (its examples, extended for a conflicted project and a
refused resolution); a manual check in a browser against `ctxm serve` with a temporary home, a conflicted project, and
afterwards `ctxm status` on it.

## Release notes
The web UI shows your projects' status and diffs and resolves conflicts in a merge view.

## Log
- 2026-10-12: created by the Leader (outline). Milestone 4, wave 3.
- 2026-10-13: written in full by the Leader while TSK-018 is in review round 2. Milestone 4, wave 4. References
  pending (librarian).
- 2026-10-13: librarian batch 81b4d01 set `wiki:` and Must read (no flags). Dispatched to worker (worktree), milestone 4 wave 4.
- 2026-10-13: submission 1e2ec0a on task/TSK-020-web-ui-projects (five project screens, merge view from
  @codemirror/merge, resolveConflict sent with the exact reviewed request; worker's own headless Chrome probe: no CSP
  violation in the merge view, tab size kept — TSK-019's note on blocked style attributes corrected in docs). Worker's
  lines:
  Wiki: must-read wiki/pages/web-ui/structure.md — screens load with `{#await}` on a `$derived` client call and errors go to ErrorBox, and the stub reads the contract's examples; I extended both patterns for the project screens and the project stub
  Wiki: must-read wiki/pages/web-ui/README.md — the resolve flow: the merge view edits `current` against `rendered`, then planResolution, review with every mark, and resolveConflict with that planId only after confirmation; `plan-changed` means review again
  Wiki: must-read wiki/pages/server/api-contract.md — apply/update/unapply are CLI-only in 0.1, and getIncoming is shown read-only with `ctxm update --yes <id>`
  Wiki: must-read wiki/pages/development/web-toolchain.md — change the lock only with `npm install --package-lock-only` through the flake's npm, never `npm install` in web/; the shell rebuilt node_modules from the new lock
  Wiki: read wiki/pages/server/local-server.md, wiki/pages/core/history/resolve.md, wiki/pages/testing/e2e.md, wiki/pages/testing/probes/server-probes.md, wiki/pages/development/working-in-worktrees.md
  Wiki: updated wiki/pages/web-ui/structure.md, wiki/pages/web-ui/README.md
  Wiki: created wiki/pages/web-ui/browser-check.md (a conflicted project from the CLI; driving headless Chrome over CDP with Node's global WebSocket; collecting CSP violations, with a control)
  Wiki: saved ~15 min (working-in-worktrees.md: one command per call, HOME-setting commands go in a script; server-probes.md: stopping the server by its PID from `ss -ltnp`)
  Wiki: cost ~15 min (how to check the CSP behaviour in a real browser without npm packages; now in web-ui/browser-check.md)
  Dependency: @codemirror/merge ^6.12.2 (runtime) — the merge view that the task's Goal and criteria name ("CodeMirror's merge view"). Alternatives considered: two separate CodeMirror editors side by side, with no chunk alignment, highlighting or take-their-chunk; the criteria name the merge view. Transitive: @codemirror/language 6.13.1, @codemirror/streamparser 6.0.0, @lezer/common 1.5.3, @lezer/highlight 1.2.5, @lezer/lr 1.4.11 (style-mod, state and view were already locked). All are MIT, from registry.npmjs.org, with integrity hashes and no install scripts. Build impact: 6 more Nix fetches for the dev shell's node_modules; the bundle grows to 334,591 bytes of JS.
  Proposed: records/build/software-development-and-management/proposed/web-toolchain-package-list.md
- 2026-10-13: dispatched to reviewer, review round 1.
- 2026-10-13: review round 1: CHANGES REQUESTED (blocking: editing in the merge view turns CRLF and lone CR line
  endings into LF in the resolution's content, against ADR-006, untested; non-blocking: a broken wrap in the web-ui
  README, a long line in docs/web-ui.md). @codemirror/merge accepted by the reviewer (not owner). Reviewer's lines:
  Dependency: @codemirror/merge 6.12.2 — accepted (first-party CodeMirror, transitive @codemirror/language, @codemirror/streamparser, @lezer/common, @lezer/highlight, @lezer/lr; all MIT, registry.npmjs.org, integrity hashes, no install scripts; 6 more Nix fetches, bundle about 0.27 → 0.33 MB; no new maintainer or ecosystem, so not owner)
  Wiki: must-read wiki/pages/web-ui/structure.md — screens load with `{#await}` on a `$derived` client call and errors go to ErrorBox; writes ask first and a refusal keeps the review open with the server's word (checked against ConflictScreen/ResolutionReviewPanel)
  Wiki: must-read wiki/pages/web-ui/README.md — the resolve flow: planResolution, review with every mark, resolveConflict with that planId only after confirmation, `409 plan-changed` means review again; `current: null` written again is `create`
  Wiki: must-read wiki/pages/server/api-contract.md — apply/update/unapply are CLI-only in 0.1; `Label.shown` is the only displayed form, DiffLines and messages are already escaped
  Wiki: must-read wiki/pages/development/web-toolchain.md — the ADR-012 lock review: only `registry.npmjs.org`, integrity on every entry, no `hasInstallScript`, license tally; the accepted set is TSK-019's (hence the proposed list update)
  Wiki: also used wiki/pages/core/formats/text-and-whole-file.md, wiki/pages/core/formats/conflict-markers.md, records TSK-006 (line endings kept per file)
  Wiki: missing web-ui pages say nothing about keeping a file's line endings through an editable CodeMirror (my note: agents/reviewer/codemirror-line-endings.md)
  Wiki: saved ~10 min (web-toolchain.md: lock review checklist)
  Wiki: cost ~10 min (whether the project has a line-ending rule beyond the format handlers; found in TSK-006/ADR-006, not in the web-ui pages)
- 2026-10-13: back to the worker, review round 2/3.
- 2026-10-13: round 2 submission 3a2ae4a (each merge-view side gets the file's main line ending as `lineSeparator`,
  read back with `sliceDoc`; byte-for-byte tests for CRLF, LF, lone CR, mixed). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/structure.md — the stub reads the contract's examples and adds its own cases; I added the CRLF case to the stub's hostile project, as that page describes for project-cases.ts
  Wiki: must-read wiki/pages/web-ui/README.md — content goes into the editor raw and must come back unchanged; I added a "Line endings" bullet
  Wiki: must-read wiki/pages/server/api-contract.md — `Content` is raw bytes for the editor, so the resolution's `content` must be the file's bytes with only the user's edits
  Wiki: must-read wiki/pages/development/web-toolchain.md — no new package: `lineSeparator` and `sliceDoc` are in @codemirror/state, which is already locked
  Wiki: read agents/reviewer/codemirror-line-endings.md (the reviewer's note)
  Wiki: updated wiki/pages/web-ui/README.md (Line endings bullet: the separator facet plus `sliceDoc`, because `doc.toString()` joins with `\n`), wiki/pages/web-ui/structure.md (line-endings.ts in the layout table)
  Wiki: cost ~5 min (`doc.toString()` ignores `lineSeparator`; now in web-ui/README.md)
- 2026-10-13: dispatched to reviewer, review round 2.
- 2026-10-13: review round 2: CHANGES REQUESTED (blocking: line breaks that arrive other than by typing — the merge
  view's take-the-template's-chunk arrow, paste, and the core's `\n`-ended marker lines in a CRLF file — stay inside
  their line, giving mixed endings and glued lines; the stub's CRLF case ends markers in `\r\n`, which the core never
  writes). Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/structure.md — the stub adds its own cases to the contract's examples (project-cases.ts); checked the new CRLF case against what the core really writes
  Wiki: must-read wiki/pages/web-ui/README.md — Content goes into the editor raw and must come back unchanged; the new "Line endings" bullet describes the facet plus sliceDoc
  Wiki: must-read wiki/pages/server/api-contract.md — `Content` is raw bytes for the editor; the resolution's `content` must be the file's bytes with only the user's edits
  Wiki: must-read wiki/pages/development/web-toolchain.md — no new package in this round (lineSeparator and sliceDoc are in the locked @codemirror/state), so no lock review needed
  Wiki: also used wiki/pages/core/formats/conflict-markers.md (markers end in `\n` in CRLF files), wiki/pages/core/formats/text-and-whole-file.md (inserted text takes the file's line ending)
  Wiki: missing web-ui pages do not point to the core's line-ending and marker-byte rules that an editable resolution must follow (extended my note agents/reviewer/codemirror-line-endings.md)
  Wiki: saved ~10 min (conflict-markers.md: the exact marker line endings in CRLF files)
  Wiki: cost ~5 min (how @codemirror/merge's revert arrow builds its inserted text; read from node_modules)
- 2026-10-13: Leader: wiki/pages/core/formats/conflict-markers.md and text-and-whole-file.md passed to the worker as
  reading (librarian to add them to `wiki:` at maintenance). Back to the worker, review round 3/3 (last).
- 2026-10-13: round 3 submission e1d996a (the core's line-ending rule: the file's style is its first line break; the
  editor shows `\n` lines; breaks that differ from the style are kept per line until the line is edited; every new
  break, from typing, paste or the merge arrow, takes the style; stub `crlf.md` in the core's real shape). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/structure.md — the stub reads the contract's examples and adds its own cases; I changed the stub's `crlf.md` case to the core's real shape
  Wiki: must-read wiki/pages/web-ui/README.md — content goes into the editor raw and must come back unchanged; I rewrote its "Line endings" bullet to follow the core's rule
  Wiki: must-read wiki/pages/server/api-contract.md — `Content` is raw bytes, so the resolution's content is the file's bytes with only the user's edits
  Wiki: must-read wiki/pages/development/web-toolchain.md — no new package: `clipboardInputFilter`, `lineSeparator`, StateField and Facet are already in the locked @codemirror/view and @codemirror/state
  Wiki: also used wiki/pages/core/formats/text-and-whole-file.md — the file's style is that of its first line break, `\n` without one, and a lone `\r` is not a line break
  Wiki: also used wiki/pages/core/formats/conflict-markers.md — the core's markers end in `\n` also in a CRLF file
  Wiki: read agents/reviewer/codemirror-line-endings.md
  Wiki: updated wiki/pages/web-ui/README.md (Line endings bullet: the core's rule, links to both core pages; the CodeMirror pitfalls are in the header comment of `web/src/lib/line-endings.ts`)
  Wiki: saved ~10 min (core/formats/text-and-whole-file.md: the exact line-ending rule to copy)
- 2026-10-13: dispatched to reviewer, review round 3.
- 2026-10-13: review round 3: PASS (non-blocking: the merge view has no undo history → proposed
  `merge-view-undo` by the Leader; the stub's `crlf.md` conflict is two-way while the core writes three-way). Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/structure.md — the stub adds its own cases to the contract's examples; checked that `crlf.md` now has the core's marker shape
  Wiki: must-read wiki/pages/web-ui/README.md — Content goes into the editor raw and must come back as the file's bytes with only the user's edits; the Line endings bullet now names the core's rule and links both core pages
  Wiki: must-read wiki/pages/server/api-contract.md — `Content` is raw bytes; the resolution's `content` is built by `fileTextOf` from those bytes
  Wiki: must-read wiki/pages/development/web-toolchain.md — no new package this round (StateField, Facet, lineSeparator, clipboardInputFilter are in the locked @codemirror/state and view)
  Wiki: also used wiki/pages/core/formats/text-and-whole-file.md (file style = first break, lone `\r` no break), wiki/pages/core/formats/conflict-markers.md (markers end in `\n` in CRLF files)
  Wiki: saved ~10 min (text-and-whole-file.md and conflict-markers.md: the exact rules to check the probe against)
  Wiki: cost ~5 min (running a TS module from web/ under Node: type stripping is refused inside node_modules; a probe outside it that imports by relative path works)
- 2026-10-13: merged into main (6d43ace); scripts/check.sh ok.
