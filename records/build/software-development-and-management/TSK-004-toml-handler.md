---
id: TSK-004
title: TOML handler — key-merge with comments kept, 3-way per key
status: completed
requirement: REQ-001
release: 0.1
milestone: 1
branch: task/TSK-004-toml-handler
depends_on: [TSK-002]
scope: [Cargo.toml, Cargo.lock, crates/core/Cargo.toml, crates/core/src/lib.rs, crates/core/src/strategy.rs, crates/core/src/text/mod.rs (match arm), crates/core/src/whole_file/mod.rs (match arm), crates/core/src/toml/**, crates/core/tests/vectors/operations.rs, tests/vectors/toml/**, tests/vectors/README.md, wiki/pages/**]
wiki:
  - wiki/pages/core/formats/text-and-whole-file.md   # closest model: the handler TSK-002 finished
  - wiki/pages/core/history/update-and-unapply.md   # per-key then line-based 3-way on update
  - wiki/pages/testing/golden-vectors.md   # what vectors must show (comments kept)
  - wiki/pages/glossary/library-terms.md   # strategy
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, 2026-10-11)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/formats/toml.md   # the handler this task builds
- wiki/pages/core/formats/README.md   # handler interface from TSK-002 and handler rules
- wiki/pages/core/library/templates.md   # key-merge strategy and its default for TOML
- wiki/pages/development/golden-vectors.md   # where and how vectors are laid out

## Goal
TOML configuration files combine by table and key, so a fragment can add or override settings in a project's config
without losing its comments or layout, and updates merge key by key (ADR-006).

## Acceptance criteria
```gherkin
Scenario: missing keys are added
  Given a file with table [a] holding key x, and a fragment with [a] holding keys x and y
  When they are combined with key-merge
  Then [a] keeps its x and gains y

Scenario: a key is overridden when asked
  Given the same file and fragment, with the fragment marked to override
  When they are combined
  Then x has the fragment's value and every other key is unchanged

Scenario: comments and layout are kept
  Given a file with comments and blank lines between keys
  When a fragment adds a key
  Then every comment and blank line of the file is still in place

Scenario: a 3-way update merges per key
  Given a local change to key x and a new render that changed key y
  When the update merges them
  Then both changes are kept without a conflict

Scenario: the same key changed on both sides is a conflict
  Given a local change and a new render that set key x to different values
  When the update merges them
  Then a conflict names the key with both values
```

## Constraints
- Uses the handler interface from TSK-002; approved dependency: `toml_edit`. Its scope overlaps TSK-003's
  only in its registration lines (see the shared-files constraint).
- Every scenario is covered by golden vectors under `tests/vectors/toml/`.
- Shared with the other wave-3 task (TSK-003/TSK-004), registration lines only: `Cargo.toml`, `Cargo.lock`,
  `crates/core/src/lib.rs`, `crates/core/src/strategy.rs` (one new variant each: `section-merge` / `key-merge`),
  `crates/core/tests/vectors/operations.rs`, `tests/vectors/README.md`. The task merged second brings `main` into its
  branch before review and keeps both sides.

## Out of scope
- Arrays of tables merged by element (they are replaced as a whole; say so in the wiki); INI and properties.

## Testing notes
Include a real `Cargo.toml`-shaped and a `pyproject.toml`-shaped file among the vectors.

## Release notes
TOML files combine and update by key, keeping comments.

## Log
- 2026-10-11: created by the Leader (release plan 0.1, milestone 1, wave 3).
- 2026-10-11: dispatched to worker (worktree), branch task/TSK-004-toml-handler from main @ b0d35e0, in parallel with the other wave-3 task.
- 2026-10-11: Leader: scope corrected to the layout TSK-002 built (`crates/core/src/<format>/`, not `formats/`); shared registration lines declared.
- 2026-10-11: Leader: scope extended by the exhaustive-match arms its new `Strategy` variant forces in `crates/core/src/text/mod.rs` and `crates/core/src/whole_file/mod.rs` (one `UnsupportedStrategy` arm each; planning gap, shared with the other wave-3 task).
- 2026-10-11: submission 9eff1c4 on task/TSK-004-toml-handler. Worker's lines:
  Wiki: must-read wiki/pages/core/formats/toml.md — design said unit is table then key, arrays of tables replaced whole, key-merge default for existing TOML (ADR-003/006)
  Wiki: must-read wiki/pages/core/formats/README.md — the `FormatHandler` interface (`combine` plus overridable `merge`) and the rule that handlers preserve formatting and comments
  Wiki: must-read wiki/pages/core/library/templates.md — key-merge is the TOML strategy and the default when a TOML target exists with no strategy set
  Wiki: must-read wiki/pages/development/golden-vectors.md — case layout (`operation`, inputs by name, `expected` or `expected-conflict`) and that `operations.rs` maps operation names
  Wiki: also used wiki/pages/core/formats/text-and-whole-file.md, wiki/pages/core/history/update-and-unapply.md, wiki/pages/testing/golden-vectors.md
  Wiki: updated wiki/pages/core/formats/toml.md (full handler description), wiki/pages/core/formats/README.md (TOML built), wiki/pages/core/formats/text-and-whole-file.md (text rejects key-merge), wiki/pages/development/golden-vectors.md and tests/vectors/README.md (new operations, toml vectors)
  Wiki: saved ~10 min (toml.md and the formats README gave the design and interface straight away) | cost ~10 min (finding the `toml_edit` 0.22 position and decor API, and why a new table landed without a blank line)
  Proposed: records/build/software-development-and-management/proposed/handler-error-for-invalid-content.md
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (3 blocking: CRLF files rewritten to LF; conflict blocks name the wrong key / invalid TOML for dotted keys, table-vs-value, arrays of tables; 4-argument test helper. 5 non-blocking). Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/toml.md — arrays of tables are replaced whole in 0.1, and the update merges per key first (ADR-004/006)
  Wiki: must-read wiki/pages/core/formats/README.md — rule (ADR-006): handlers preserve formatting and comments; an apply changes only what it must (basis of item 1)
  Wiki: must-read wiki/pages/core/library/templates.md — with no strategy set, an existing TOML target uses `key-merge` (ADR-003); checked by the `no-strategy-defaults-to-key-merge` vector
  Wiki: must-read wiki/pages/development/golden-vectors.md — `operations.rs` maps operation names; a new format adds its operations there (checked against `combine-toml`, `combine-toml-override`, `three-way-merge-toml`)
  Wiki: also used wiki/pages/core/history/update-and-unapply.md (ADR-004: conflicts never resolved silently), wiki/pages/core/formats/text-and-whole-file.md
  Wiki: missing toml_edit pitfalls (CRLF dropped, dotted-key names, how `Item` renders); noted in agents/reviewer/toml-edit-line-endings-and-dotted-keys.md
  Wiki: saved ~5 min (formats/README.md gave the interface and the ADR-006 rule) | cost ~10 min (probing toml_edit's behaviour on line endings and dotted keys)
- 2026-10-11: Leader: scope extended by `crates/core/Cargo.toml` (dependency line; planning gap, also for TSK-003). Proposed item committed on the branch is accepted (it lands in proposed/ with the merge). Findings sent to the worker, review round 1/3.
- 2026-10-11: resubmission 00f4399 (3 blocking fixed; 4, 6 fixed; 5, 7 skipped). Worker's lines:
  Wiki: must-read wiki/pages/core/formats/toml.md — design: unit is table then key, arrays of tables replaced whole, key-merge default; now also documents CRLF, dotted-key conflicts and the line fallback
  Wiki: must-read wiki/pages/core/formats/README.md — handlers preserve formatting and comments (ADR-006), which is the rule the CRLF fix serves
  Wiki: must-read wiki/pages/core/library/templates.md — key-merge is the TOML strategy and the default for an existing TOML target
  Wiki: must-read wiki/pages/development/golden-vectors.md — case layout; a conflict case uses `expected-conflict`; the vectors are the three new cases
  Wiki: also used wiki/pages/core/formats/text-and-whole-file.md (the `combination` test-builder pattern)
  Wiki: updated wiki/pages/core/formats/toml.md
  Wiki: saved ~5 min (the `text/tests.rs` builder pattern) | cost ~10 min (borrow-checker restructuring of the conflict path, and finding how `toml_edit` marks dotted tables)
- 2026-10-11: dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: PASS (non-blocking: one table conflict sends the whole file through the line merge — safe, documented; small nits; cosmetic `a= 5` and the invalid-TOML warning remain, the latter in proposed/). Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/toml.md — arrays of tables are replaced whole and the update merges per key first. The page now also covers CRLF, dotted-key conflicts and the line-based fallback, which match the code.
  Wiki: must-read wiki/pages/core/formats/README.md — rule (ADR-006): handlers preserve formatting; I checked the CRLF fix against it.
  Wiki: must-read wiki/pages/core/library/templates.md — with no strategy set, an existing TOML target uses `key-merge` (ADR-003); this is unchanged and still covered by its vector.
  Wiki: must-read wiki/pages/development/golden-vectors.md — a conflict case uses `expected-conflict`; the three new update cases follow that layout.
  Wiki: also used wiki/pages/core/history/update-and-unapply.md (ADR-004: conflicts are marked, never resolved silently; the line-based fallback still meets this)
  Wiki: missing toml_edit pitfalls; still noted in agents/reviewer/toml-edit-line-endings-and-dotted-keys.md for the librarian
  Wiki: saved ~5 min (round 1 probe reused) | cost ~0 min
