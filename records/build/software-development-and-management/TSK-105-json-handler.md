---
id: TSK-105
title: "Core: JSON handler — json-merge and json-override on apply"
status: completed
requirement: REQ-005
release: 0.5
milestone: 1
branch: task/TSK-105-json-handler
depends_on: []
scope: [crates/core/src/json/**, crates/core/tests/vectors/operations.rs, crates/core/src/apply/tests/refusals.rs, tests/e2e/tests/cli_apply.rs, crates/core/src/merge_type.rs, crates/core/src/handler.rs, crates/core/src/words.rs, crates/core/src/apply/format.rs, crates/core/src/lib.rs, crates/core/Cargo.toml, Cargo.toml, Cargo.lock, THIRD-PARTY-NOTICES, tests/vectors/json/**, tests/vectors/README.md, wiki/pages/core/formats/**]
wiki:
  - wiki/pages/core/formats/edge-shapes.md   # inputs every handler must survive (CRLF, BOM, empty); use for the vectors
  - wiki/pages/core/formats/text-and-whole-file.md   # how the non-structured handlers combine and warn
  - wiki/pages/core/library/templates.md   # the default merge type per format (json-merge for .json)
  - wiki/pages/development/rust-workspace.md   # crate layout and conventions for the new json module and dependency
  - wiki/pages/development/packaging/README.md   # THIRD-PARTY-NOTICES for a new dependency
  - wiki/pages/testing/probe-matrices.md   # line-ending and unreadable-content inputs to probe (reviewer)
  - wiki/pages/glossary/library-terms.md   # merge type, json-merge, json-override
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-09 — REQ-005 "Approved", plan "Approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/formats/toml/README.md   # closest model: a key-level handler with merge and override types, layout kept
- wiki/pages/core/formats/merge-types.md   # which handler offers which merge type; the one rule to extend
[worker, reviewer]
- wiki/pages/core/formats/handler-pitfalls.md   # line endings, BOM, layout traps a new handler meets
[worker, tester]
- wiki/pages/development/golden-vectors.md   # the vector layout and harness for tests/vectors/json/

## Goal
A `.json` target (`.claude/settings.json`, `.mcp.json`) merges with a template's fragment instead of being replaced
whole (REQ-005 §1.1, ADR-020 §1–4). Objects merge by key, all the way down; arrays take the fragment's missing entries
(union). `json-merge` keeps the project's value where both have a key with different non-object values and is the
default for `.json`; `json-override` lets the template's value win.

## Acceptance criteria
```gherkin
Scenario: a template adds to an existing settings file
  Given a project .claude/settings.json with permissions.allow ["Bash(ls)"] and its own key "model"
  And a fragment with permissions.allow ["Bash(ls)", "Bash(git status)"] and a hook
  When it is applied with json-merge (or no merge type)
  Then permissions.allow is ["Bash(ls)", "Bash(git status)"], the hook is added, and "model" stays

Scenario: which value wins on a clash
  Given both sides have the key "model" with different values
  When applied with json-merge the project's value stays
  And when applied with json-override the template's value is written

Scenario: the layout stays
  Given an existing file with its own key order and an indentation of 4 spaces
  When a fragment is merged in
  Then the existing keys keep their order and indentation, new keys follow at their level in the fragment's order

Scenario: invalid JSON is left alone
  Given an existing file or a fragment that is not valid JSON
  When it is applied
  Then the file is left unchanged and a warning names the file and which side is invalid

Scenario: vectors and checks
  When scripts/check.sh runs
  Then golden vectors in tests/vectors/json/ for each scenario above pass, and every other check passes
```

## Constraints
- ADR-020 is the rule; ADR-006 and ADR-011 for the handler interface and merge-type catalogue.
- The core does no IO (ADR-002). A new dependency is weighed by the reviewer (ADR-012) and its notice is in
  `THIRD-PARTY-NOTICES` (`scripts/check-notices.sh`).
- Other formats behave exactly as before.

## Out of scope
- `ctxm update` and `ctxm unapply` per key (TSK-106, TSK-107): until then they use the default line merge.
- The JSON merge types in the API contract, web editor and CLI docs (TSK-108).
- `.jsonc`, YAML.

## Testing notes
- Golden vectors (inputs + operation + merge type → expected) and core unit tests; `scripts/check.sh`.

## Release notes
- JSON files such as `.claude/settings.json` and `.mcp.json` now merge by key (`json-merge`, `json-override`);
  arrays get the template's missing entries.

## Log
- 2026-11-09: written by the Leader from REQ-005 and ADR-020. Wave 1, milestone 1.
- 2026-11-09: librarian release-start batch 3e23980 set wiki: and Must read. Dispatched to worker (worktree), wave 1.
- 2026-11-09: Exception (worker, b6bf6bf, input-required): scripts/check.sh needs three files outside scope (vector harness `combine-json` operation; refusals test expects the "text" handler for .json; cli_apply e2e expects `replace` where the .json default is now `json-merge`). Leader's decision: option a, scope extended by crates/core/tests/vectors/operations.rs, crates/core/src/apply/tests/refusals.rs, tests/e2e/tests/cli_apply.rs (cli_apply.rs is also in TSK-108's scope; TSK-108 starts after this merge). Same branch, same worker.
  Wiki: must-read wiki/pages/core/formats/toml/README.md — invalid content is an `Unreadable` warning, not a `HandlerError`, so a batch goes on; JSON does the same with `InvalidJson`
  Wiki: must-read wiki/pages/core/formats/merge-types.md — `combine` refuses only on `Some(other)`, never on `None`; the JSON handler keeps that
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — the BOM stays first and new lines take the file's line ending (`line_ending.rs`)
  Wiki: must-read wiki/pages/development/golden-vectors.md — a new format adds its operation to `operations.rs`; that file is outside the scope, hence this exception
  Wiki: also used wiki/pages/core/formats/edge-shapes.md, wiki/pages/development/rust-workspace.md
  Wiki: created wiki/pages/core/formats/json/README.md, wiki/pages/core/formats/json/layout.md
  Wiki: updated wiki/pages/core/formats/README.md, wiki/pages/core/formats/merge-types.md, wiki/pages/core/formats/edge-shapes.md
  Wiki: saved ~10 min (toml/README.md: the handler shape and invalid-content pattern to copy) | cost ~5 min (finding out that the vector harness is outside the scope)
  Proposed: records/build/software-development-and-management/proposed/json-default-merge-type-in-wiki.md
- 2026-11-09: worker submission 10b4e33 (on b6bf6bf); to the reviewer (round 1/3).
  Wiki: missing — wiki/pages/core/library/templates.md (the rule line on default merge types), wiki/pages/development/golden-vectors.md (list of operations) and wiki/pages/glossary/library-terms.md are out of scope and now out of date (filed as proposed)
  Proposed: records/build/software-development-and-management/proposed/json-default-merge-type-in-wiki.md
- 2026-11-09: review round 1/3 PASS (probe crate, ~35 inputs: no panic, data loss or overlapping edits). Non-blocking: (1) number.rs:36 huge exponents saturate, so two different numbers compare equal; (2) two different lone surrogates count as one key (safe side; json/layout.md wording); (3) ADR-020 §7: replace and skip-if-exists have no JSON golden vectors; (4) openapi enums lack the JSON words until TSK-108. Merged into main. (1)–(3) → correction TSK-113 after TSK-107 (json/** is in TSK-106/107 scope).
  Wiki: must-read wiki/pages/core/formats/toml/README.md — invalid content is an Unreadable warning (not a HandlerError) and a batch goes on; checked that JSON returns InvalidJson the same way for None, json-merge and json-override
  Wiki: must-read wiki/pages/core/formats/merge-types.md — combine refuses only Some(other) and never None; checked json/mod.rs:51-60 and the handler table row
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — an offset-based edit plan must not let an edit land inside a replaced range; checked that a replaced value is never recursed into and that insertions sort after replacements at the same offset (probe case 1)
  Wiki: read wiki/pages/testing/probe-matrices.md (unreadable-content loop and line-ending shapes used for the probe), wiki/pages/development/working-in-worktrees.md (probe crate recipe), records/design/architecture-management/ADR-020-json-merge.md, .claude/rules/clean-code.md, wiki/guidelines.md
  Wiki: also used wiki/pages/core/formats/edge-shapes.md
  Wiki: saved ~10 min (working-in-worktrees.md probe crate recipe) | cost ~2 min (whether the vector harness can check warnings: it cannot, so warnings rest on unit tests)
