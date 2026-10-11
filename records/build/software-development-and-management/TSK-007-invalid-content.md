---
id: TSK-007
title: Content a handler cannot read is reported as such, never silently changed into another merge
status: completed
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-007-invalid-content
depends_on: [TSK-008]
scope: [crates/core/src/handler.rs, crates/core/src/lib.rs (exports), crates/core/src/toml/mod.rs, crates/core/src/toml/tests.rs, crates/core/src/toml/tests/**, crates/core/src/markdown/mod.rs, crates/core/src/markdown/tests/** (new topic file + its registration line), crates/core/tests/vectors/** (only if a new outcome kind needs it), tests/vectors/toml/**, tests/vectors/markdown/**, tests/e2e/** (only to follow a renamed warning or error; never weaken a check), wiki/pages/core/formats/**]
wiki:
  - wiki/pages/core/history/update-and-unapply.md   # 3-way update keeps its safe fallback on invalid content
  - wiki/pages/development/golden-vectors.md   # a new outcome kind may need a runner change
  - wiki/pages/testing/e2e.md   # e2e checks that follow a renamed warning or error
  - wiki/pages/core/library/templates.md   # merge types and warnings
rounds: { review: 2/3, defect: 0/3 }
found_by: [TSK-004 worker, TSK-005 reviewer]
approved_by: adam koc (chat, 2026-10-11 — "yes to all three"; proposed handler-error-for-invalid-content)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/formats/toml.md   # current wrong-reason behaviour for invalid TOML
- wiki/pages/core/formats/markdown.md   # non-UTF-8 content today; the page this task updates
- wiki/pages/core/formats/handler-pitfalls.md   # fallbacks and what must stay unchanged

## Goal
When a handler cannot read the existing file or the fragment (invalid TOML, Markdown that is not UTF-8), the user is
told exactly that, the file is left as it was, and the requested merge type is never quietly replaced by another
(REQ-001 P1; ADR-011).

## Acceptance criteria
```gherkin
Scenario: an invalid TOML file is reported as invalid
  Given an existing TOML file that does not parse, and a valid fragment
  When they are combined with toml-merge
  Then the file is unchanged and the report names the target and says its content is invalid TOML

Scenario: an invalid TOML fragment is reported as invalid
  Given a valid TOML file and a fragment that does not parse
  When they are combined with toml-merge or toml-override
  Then the file is unchanged and the report names the target and says the fragment is invalid TOML

Scenario: non-UTF-8 Markdown is not merged by appending
  Given a Markdown file or fragment that is not valid UTF-8
  When it is combined with markdown-merge or markdown-replace
  Then the file is unchanged and the report names the target and says the content cannot be read as text

Scenario: the right reason is given
  Given any of the cases above
  When the report is shown
  Then it never says the file was skipped because it already exists

Scenario: valid content behaves as before
  Given valid TOML and Markdown inputs
  When they are combined with any merge type
  Then every existing golden vector still passes unchanged
```

## Constraints
- Decide whether "invalid content" is an error (nothing produced) or a warning with the file unchanged, and say why
  in the wiki; either way the file is never changed and the reason is specific.
- 3-way update on invalid content keeps its current safe fallback (line merge or conflict); state it in the wiki.
- Shared lines with TSK-006: `lib.rs` and the `mod` registration lines in `markdown/tests/`.

## Out of scope
- Line endings (TSK-006); encodings other than UTF-8 (no conversion is attempted).

## Testing notes
Invalid TOML: an unclosed table header; non-UTF-8 Markdown: a Latin-1 "é" byte (0xE9).

## Release notes
Unreadable TOML or Markdown is reported with the real reason and never merged by a different rule.

## Log
- 2026-10-11: created by the Leader from proposed/handler-error-for-invalid-content.md (owner: "yes to all three"). Milestone 2, wave 4 (with TSK-006).
- 2026-10-11: librarian references batch 309ceb8 set `wiki:` and Must read.
- 2026-10-11: dispatched to worker (worktree) after TSK-008 merged, in parallel with the other wave-4 task.
- 2026-10-11: submission 7635e26 on task/TSK-007-invalid-content. Worker's lines:
  Wiki: must-read wiki/pages/core/formats/toml.md — invalid TOML was returned as `SkippedExisting`, the wrong reason; the 3-way update falls back to a line merge on invalid TOML.
  Wiki: must-read wiki/pages/core/formats/markdown.md — non-UTF-8 text was appended unread by both Markdown merge types.
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — a handler changes only what must change; the BOM and line-ending rules stayed intact.
  Wiki: read wiki/pages/development/golden-vectors.md (the runner compares warnings in no vector, so unit tests cover them; I added two vectors with unchanged output)
  Wiki: updated wiki/pages/core/formats/toml.md (invalid-content warning and why it is a warning, fallback of update) and wiki/pages/core/formats/markdown.md (non-UTF-8 behaviour; trimmed to stay under the 600-word limit)
  Wiki: saved ~5 min (golden-vectors.md) | cost ~3 min (a stray stdin-waiting `cat` and a refused heredoc-plus-command call; see working-in-worktrees.md)
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (1 blocking: `toml/tests.rs` 222 lines over the 200 limit. Non-blocking: lossy UTF-8 conversion relies on an unstated invariant; vague wiki line; missing doc comment. Full probe matrix confirms behaviour). Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/toml.md — invalid TOML used to return `SkippedExisting`; the 3-way update falls back to the line merge when base, ours or theirs is invalid TOML (probe confirmed a conflict).
  Wiki: must-read wiki/pages/core/formats/markdown.md — non-UTF-8 text used to be appended unread; replace and skip-if-exists act on whole bytes (probe confirmed both are unchanged).
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — the BOM stays first and CRLF is kept; the BOM+CRLF+non-UTF-8 probe confirmed the file is byte-identical.
  Wiki: read wiki/pages/development/working-in-worktrees.md (probe crate recipe), wiki/pages/core/history/update-and-unapply.md
  Wiki: saved ~10 min (working-in-worktrees.md, probe crate recipe worked first try) | cost ~0 min
- 2026-10-11: Leader decision: option (b) — scope extended to `crates/core/src/toml/tests/**`; split the TOML tests by topic (pure move) with the invalid-content tests in their own file. Findings sent to the worker, review round 1/3.
- 2026-10-11: round-1 fixes 26a75f2 (TOML tests split into toml/tests/{mod,combine,update,invalid_content}.rs; Markdown texts read once), main merged in 517fa26 (conflict in markdown/tests/mod.rs), wiki trim 17edee4. The worker's Submission text never reached the Leader (twice); dispatched to reviewer, review round 2, with the commits instead.
- 2026-10-11: review round 2: PASS (TOML test split verified function by function; merge lost nothing; probes identical on the merged code. Nitpick: one blank line removed in markdown/mod.rs). Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/toml.md — invalid content gives an `Unreadable` warning, not a `HandlerError`, so a batch carries on with its other targets; the update falls back to a line merge (probe: conflict).
  Wiki: must-read wiki/pages/core/formats/markdown.md — non-UTF-8 content leaves the file unchanged, never an append; checked against the merged TSK-006 text.
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — the BOM stays first and the line ending is kept; the BOM+CRLF+non-UTF-8 probe left the file byte-identical after the TSK-006 merge.
  Wiki: read wiki/pages/development/working-in-worktrees.md (probe crate recipe; I refreshed the probe's Cargo.lock after the merge)
  Wiki: saved ~10 min (working-in-worktrees.md, reused the round-1 probe) | cost ~2 min (python3 is not on the host; used awk to split the test functions)
- 2026-10-11: merged into main; scripts/check.sh on main: all ok.
