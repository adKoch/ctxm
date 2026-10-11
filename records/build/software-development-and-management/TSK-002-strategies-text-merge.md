---
id: TSK-002
title: Strategies, plain text and whole-file handlers, 3-way text merge
status: completed
requirement: REQ-001
release: 0.1
milestone: 1
branch: task/TSK-002-strategies-text-merge
depends_on: [TSK-001]
scope: [LICENSE, Cargo.toml, Cargo.lock, crates/core/**, tests/vectors/text/**, tests/vectors/whole-file/**, tests/vectors/README.md, wiki/pages/**]
wiki:
  - wiki/pages/development/golden-vectors.md   # vector layout and runner from TSK-001
  - wiki/pages/testing/golden-vectors.md   # what vectors must show, including conflicts
  - wiki/pages/architecture/workspace.md   # diffy approved, no git merge-file (ADR-009), core without IO
  - wiki/pages/development/rust-workspace.md   # code and dependency rules
  - wiki/pages/glossary/project-terms.md   # 3-way merge, base, rendered, current
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, 2026-10-11)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/formats/text-and-whole-file.md   # the handlers this task builds
- wiki/pages/core/formats/README.md   # handler interface and rules (ADR-006); this task sets the interface
- wiki/pages/core/library/templates.md   # strategies, defaults and the never-overwrite-silently rules
- wiki/pages/core/history/update-and-unapply.md   # the 3-way merge (diffy) and conflict rules

## Goal
The core can combine a fragment with an existing file by strategy (`append`, `prepend`, `replace`,
`skip-if-exists`) for plain text and for whole files, and can update a file with a 3-way merge that keeps local edits
and reports conflicts. This sets the format-handler interface that Markdown and TOML (TSK-003, TSK-004) implement
(ADR-003, ADR-004, ADR-006).

## Acceptance criteria
```gherkin
Scenario Outline: a fragment is combined with an existing text file
  Given an existing text file and a fragment
  When they are combined with <strategy>
  Then the result is <result>
  Examples:
    | strategy       | result                                   |
    | append         | the file, then the fragment              |
    | prepend        | the fragment, then the file              |
    | replace        | the fragment                             |
    | skip-if-exists | the file unchanged, with a warning       |

Scenario: duplicate lines are skipped when asked
  Given a text fragment whose lines partly exist in the file
  When it is appended with duplicate skipping on
  Then only the missing lines are added, in the fragment's order

Scenario: a file with no strategy and an unknown type is never overwritten
  Given an existing binary or unknown file and a fragment for it, with no strategy set
  When they are combined
  Then the file is unchanged and a warning names it

Scenario: a 3-way update keeps local edits
  Given a base, a locally edited current and a new render that changed other lines
  When the update merges them
  Then the result has both the local edits and the new lines, and no conflict

Scenario: overlapping changes are a conflict
  Given a local edit and a new render that changed the same lines differently
  When the update merges them
  Then a conflict is reported with both sides, and nothing is chosen silently
```

## Constraints
- Pure core: no filesystem or process calls (ADR-002). Approved dependency: `diffy`.
- License (ADR-010, owner 2026-10-11): `[workspace.package] license = "Apache-2.0"` and a `LICENSE` file with the
  unmodified Apache License 2.0 text (copy it from a vendored crate's `LICENSE-APACHE`, not from memory).
- Every scenario is covered by golden vectors under `tests/vectors/text/` and `tests/vectors/whole-file/`.
- The handler interface must let a format define its own unit of merge (sections, keys) for TSK-003 and TSK-004.

## Out of scope
- Markdown and TOML (TSK-003, TSK-004); reading or writing files; `.ctxm/` (TSK-008).

## Testing notes
Golden vectors run with `scripts/test.sh`; each scenario row maps to a named case.

## Release notes
Combine strategies for text and whole files, and 3-way updates that keep local edits.

## Log
- 2026-10-11: created by the Leader (release plan 0.1, milestone 1, wave 2).
- 2026-10-11: owner: license Apache-2.0 (ADR-010) added to scope and constraints.
- 2026-10-11: dispatched to worker (worktree), branch task/TSK-002-strategies-text-merge from main.
- 2026-10-11: submission e28c9ee on task/TSK-002-strategies-text-merge. Worker's lines:
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — whole file offers only replace or skip-if-exists, and no strategy on an unknown type means skip with a warning
  Wiki: must-read wiki/pages/core/formats/README.md — handler interface is the extension point, handlers preserve formatting, and diffy does the line-based 3-way merge in the core
  Wiki: must-read wiki/pages/core/library/templates.md — with no strategy anything other than Markdown or TOML is skipped with a warning, and nothing is overwritten silently
  Wiki: must-read wiki/pages/core/history/update-and-unapply.md — rendered is base, current is ours, the new render is theirs, and conflicts are marked and never resolved silently
  Wiki: read wiki/pages/development/golden-vectors.md, wiki/pages/testing/golden-vectors.md, wiki/pages/architecture/workspace.md, wiki/pages/development/rust-workspace.md
  Wiki: updated core/formats/text-and-whole-file.md, core/formats/README.md, development/golden-vectors.md, architecture/workspace.md, and tests/vectors/README.md
  Wiki: missing a note that `agents/worker/*.log` is not git-ignored, and how to build vector case files without multi-command shell lines
  Wiki: saved ~10 min (development/golden-vectors.md) | cost ~5 min (shell commands that git-style worktree isolation refused; had to split commands and use Write/Edit)
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (3 blocking: whole-file content is text not bytes; CRLF breaks duplicate skipping; 4-argument test helper. 5 non-blocking). Item 8 (missing must-read facts) was the Leader's relay, which shortened the worker's lines; the worker's submission had all four (see above). Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — whole file is "for binary or unknown types", only `replace` or `skip-if-exists` (basis of item 1)
  Wiki: must-read wiki/pages/core/formats/README.md — the handler defines a file type's unit of merge; the update's line merge is `diffy` in the core (ADR-009)
  Wiki: must-read wiki/pages/core/library/templates.md — ADR-003: target exists and no strategy → anything else is skipped with a warning; nothing is overwritten silently
  Wiki: must-read wiki/pages/core/history/update-and-unapply.md — rendered = base, current = ours, new render = theirs; conflicts are marked and reported, never resolved silently
  Wiki: read wiki/pages/development/rust-workspace.md, wiki/pages/architecture/workspace.md, wiki/pages/testing/golden-vectors.md, wiki/guidelines.md, records ADR-003/ADR-006
  Wiki: missing how line endings (CRLF) are handled by line-based handlers; whether transitive dependencies of approved crates are accepted in the core
  Wiki: saved ~5 min (rust-workspace.md, the clippy limit note pointed straight at the 4-argument check)
- 2026-10-11: Leader decision (within ADR-002): transitive dependencies of an approved crate are accepted; the core's own code still uses no IO/terminal crate. Findings sent to the worker, review round 1/3.
- 2026-10-11: resubmission c34567a (3 blocking fixed; suggestions 4–7 done). Worker's lines:
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — whole file offers only replace or skip-if-exists, and no strategy on an unknown type means skip with a warning
  Wiki: must-read wiki/pages/core/formats/README.md — handler interface is the extension point, handlers preserve formatting, and diffy does the line-based 3-way merge in the core
  Wiki: must-read wiki/pages/core/library/templates.md — with no strategy anything other than Markdown or TOML is skipped with a warning, and nothing is overwritten silently
  Wiki: must-read wiki/pages/core/history/update-and-unapply.md — rendered is base, current is ours, the new render is theirs, and conflicts are marked and never resolved silently
  Wiki: also used wiki/pages/development/rust-workspace.md — the 4-argument free-function limit is caught by review, not by clippy
  Wiki: updated core/formats/text-and-whole-file.md (bytes contract, missing target, CRLF, fragment repeats), core/formats/README.md, development/golden-vectors.md, architecture/workspace.md (transitive dependencies)
  Wiki: saved ~5 min (core/formats/text-and-whole-file.md) | cost ~3 min (re-finding which wiki lines went over 120 characters)
- 2026-10-11: dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: PASS (non-blocking: 1 general "transitive dependencies accepted" policy has no owner source → owner; 2 `content` helper should be a verb; 3 CRLF append without final line break mixes endings → proposed; 4 harness compares text only → proposed). Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — whole file is for binary or unknown types with only `replace` or `skip-if-exists`; checked that the bytes contract now lets binary through unconverted
  Wiki: must-read wiki/pages/core/formats/README.md — the handler defines its unit of merge; checked that `merge` stays overridable for sections or keys
  Wiki: must-read wiki/pages/core/library/templates.md — ADR-003 rules (target exists, no strategy, anything else: skip with a warning; nothing overwritten silently) apply only to an existing target, matching the new missing-target doc
  Wiki: must-read wiki/pages/core/history/update-and-unapply.md — conflicts are marked and reported, never resolved silently; unchanged since round 1
  Wiki: also used wiki/guidelines.md (rules need an owner source; item 1), wiki/pages/development/rust-workspace.md (review catches 4-argument free functions)
  Wiki: saved ~3 min (rust-workspace.md, the argument-limit check)
- 2026-10-11: merged into main (b0d35e0); scripts/check.sh on main: all ok. Tested at the milestone 1 test.
