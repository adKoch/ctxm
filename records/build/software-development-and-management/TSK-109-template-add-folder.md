---
id: TSK-109
title: "CLI: ctxm template add <name> <folder> — a whole folder in one commit"
status: completed
requirement: REQ-005
release: 0.5
milestone: 2
branch: task/TSK-109-template-add-folder
depends_on: [TSK-105]
scope: [crates/cli/src/commands/template/**, crates/cli/src/commands/template.rs, crates/cli/src/cli.rs, crates/core/src/library/author/**, crates/core/src/apply/format.rs, tests/e2e/tests/cli_template*.rs, docs/cli.md, wiki/pages/cli/template-command.md, wiki/pages/core/library/writes/**]
wiki:
  - wiki/pages/core/library/writes/storing-authored-templates.md   # how a plan becomes one library commit
  - wiki/pages/core/library/writes/README.md   # the writes folder, what each page covers
  - wiki/pages/cli/output-and-exit-codes.md   # exit 1 and error lines for a refusal
  - wiki/pages/core/library/templates.md   # default merge type per format
  - wiki/pages/core/library/template-toml.md   # the manifest the plan writes
  - wiki/pages/testing/e2e.md   # CLI e2e tests with a temporary library
  - wiki/pages/testing/probes/cli-binary-probes/README.md   # running ctxm in isolation (tester, reviewer)
  - wiki/pages/testing/library-probes/library-path-probes.md   # path inputs to probe (reviewer)
  - wiki/pages/testing/probing-refusals.md   # probing a refused folder, one case each
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-09 — REQ-005 "Approved", plan "Approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/cli/template-command.md   # closest model: template new and add, one commit
- wiki/pages/core/library/writes/authoring.md   # the path rules, code marks and refusals the folder add must reuse
[worker, reviewer]
- wiki/pages/core/library/writes/authoring-plan.md   # the AuthorPlan the folder add extends to many entries
- wiki/pages/core/formats/merge-types.md   # the default merge type of a format and what is refused

## Goal
Moving an existing set of files into the library takes one command: `ctxm template add <name> <folder>` adds every
file in the folder to the template as one library commit, each targeted at its path relative to the folder, with the
merge type its format defaults to (Markdown, TOML, JSON) and `replace` for any other file (REQ-005 §2.3; owner,
2026-11-09).

## Acceptance criteria
```gherkin
Scenario: a folder in one commit
  Given a folder with CLAUDE.md, .claude/settings.json, .claude/agents/worker.md and scripts/check.sh
  When I run ctxm template add base <folder>
  Then the library has one new commit, and ctxm show base lists each file with its relative target and merge type
  (markdown-merge, json-merge, markdown-merge, replace), the script marked CAN RUN CODE

Scenario: a merge type for the files without a default
  When I run it with --merge-type skip-if-exists
  Then files with no format default get skip-if-exists, the others keep their format's default

Scenario: a refusal changes nothing
  Given one file in the folder the template already has, or a target the path rules refuse
  When I run the command
  Then it exits 1 naming the file and the library is unchanged

Scenario: one file as before
  When I run ctxm template add with a file, as in 0.4
  Then it behaves as before; scripts/check.sh passes
```

## Constraints
- The same rules as a single add and as the editor's save (ADR-019): path rules (ADR-015), code marks (ADR-008),
  stale and unsaved refusals, one commit. No second copy of those rules.
- Symlinks are never followed (as elsewhere in ctxm); how one in the folder is reported is the worker's to propose.

## Out of scope
- A web UI folder import (REQ-005 §2.3, not chosen).

## Testing notes
- CLI e2e tests with a temporary library and folder; core unit tests if the planner changes.

## Release notes
- `ctxm template add <name> <folder>` adds a whole folder to a template in one commit.

## Log
- 2026-11-09: written by the Leader from REQ-005 and the owner's answer "replace (Recommended)". Wave 2,
  milestone 2 (needs TSK-105's JSON default).
- 2026-11-09: librarian batch 3e23980 set wiki: and Must read. core/history/ and cli/ hold 10 items: a new page there nests first (librarian flag).
- 2026-11-09: worker submission 99b1a87; to the reviewer (round 1/3).
  Wiki: must-read wiki/pages/cli/template-command.md — add turns the stored template into a request of Kept fragments plus Written entries and refuses a write onto an existing fragment or into a folder fragment; the folder add reuses exactly that
  Wiki: must-read wiki/pages/core/library/writes/authoring.md — the path rules (check_storable), merge-type support and flattening are refused inside plan_template_edit, so putting all folder files in one request covers every file
  Wiki: must-read wiki/pages/core/library/writes/authoring-plan.md — plan.entries carries per-entry risks in request order, so the last N entries are the added files and their code marks
  Wiki: must-read wiki/pages/core/formats/merge-types.md — apply/format.rs picks the handler and the default by extension (md/markdown, toml, json, case ignored); any other file has no default, hence the fallback
  Wiki: also used wiki/pages/cli/output-and-exit-codes.md (exit 1, escaped paths via `shown`)
  Wiki: updated wiki/pages/cli/template-command.md, wiki/pages/core/library/writes/authoring.md
  Wiki: saved ~10 min (template-command.md: the existing refusal and the Kept/Written model told me where folder add plugs in)
  Proposed: records/build/software-development-and-management/proposed/porcelain-added-holds-stored.md
- 2026-11-09: review round 1/3: CHANGES REQUESTED (1 blocking: wiki template-command.md claims exit 2 → 1; clap errors already exit 1). Back to the worker, review round 2/3. Leader decisions on the notes: (3) the CAN RUN CODE mark is read from the `template add` output, as the e2e test checks (`ctxm show` prints no marks; not in scope); (2) a single file equal to an existing fragment at the same path is now refused — a fix, for the RC release notes; (6) a folder add takes every file, OS clutter included — for the release notes.
  Wiki: must-read wiki/pages/cli/template-command.md — add turns the stored template into Kept plus Written entries and refuses a write onto an existing fragment or into a folder fragment; I checked that the folder add reuses that refusal for every added path
  Wiki: must-read wiki/pages/core/library/writes/authoring.md — path rules, merge-type support and flattening are refused inside plan_template_edit, so one request covers every folder file (the probes confirmed the duplicate, merge-type and control-character refusals)
  Wiki: must-read wiki/pages/core/library/writes/authoring-plan.md — plan.entries are in request order with per-entry risks, which `Added::appended`'s tail slicing relies on
  Wiki: must-read wiki/pages/core/formats/merge-types.md — Markdown, TOML and JSON have a default by extension (case ignored); any other file is skipped with no merge type, hence the `replace` fallback
  Wiki: also used wiki/pages/cli/output-and-exit-codes.md (clap errors exit 1), wiki/pages/testing/probes/cli-binary-probes/README.md (isolated runs)
  Wiki: missing — merge-types.md does not list `format_merge_type` as a caller of `default_merge_type` (already in the worker's proposed item)
  Wiki: saved ~10 min (output-and-exit-codes.md: the clap exit-1 rule made finding 1 quick to confirm)
  Proposed: none filed (the worker's records/build/software-development-and-management/proposed/porcelain-added-holds-stored.md covers the porcelain order and the merge-types.md caller)
- 2026-11-09: worker submission round 2 05ff62c (wiki sentence fixed; e2e test split); to the reviewer (round 2/3).
  Wiki: must-read wiki/pages/cli/template-command.md — the page I corrected; it now matches the exit-code rule
  Wiki: must-read wiki/pages/core/library/writes/authoring.md — unchanged this round; the path rules are still refused inside plan_template_edit
  Wiki: must-read wiki/pages/core/library/writes/authoring-plan.md — plan.entries keep request order, which finding 4's positional match relies on
  Wiki: must-read wiki/pages/core/formats/merge-types.md — unchanged this round
  Wiki: also used wiki/pages/cli/output-and-exit-codes.md (a command line clap cannot parse exits 1)
  Wiki: updated wiki/pages/cli/template-command.md
  Wiki: cost ~5 min (I had not checked output-and-exit-codes.md for how usage errors exit before writing the claim)
- 2026-11-09: review round 2/3 PASS (nitpick: template-command.md:15-17 describes the change against 0.4 rather than what the code does → librarian maintenance batch). Merged into main.
  Wiki: must-read wiki/pages/cli/template-command.md — the add bullets document the single-file and folder forms; the corrected exit-code sentence now agrees with the exit-code rule
  Wiki: must-read wiki/pages/core/library/writes/authoring.md — plan_template_edit is pure and takes the whole template after the save, so the folder add reuses its path rules and refusals with no second copy
  Wiki: must-read wiki/pages/core/library/writes/authoring-plan.md — AuthorPlan.entries keep request order, which the positional match of added files relies on
  Wiki: must-read wiki/pages/core/formats/merge-types.md — handler_for picks Markdown, TOML and JSON by extension (case ignored); any other target has no format default
  Wiki: also used wiki/pages/cli/output-and-exit-codes.md (a command line clap cannot parse exits 1)
  Wiki: saved ~5 min (output-and-exit-codes.md, settled the exit-code claim directly)
