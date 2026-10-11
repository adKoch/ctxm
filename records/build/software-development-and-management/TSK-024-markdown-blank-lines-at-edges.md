---
id: TSK-024
title: Markdown merges set inserted text apart by exactly one blank line, also at the file's edges
status: completed
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-024-markdown-blank-lines-at-edges
depends_on: [TSK-006, TSK-023]
scope: [crates/core/src/markdown/edits.rs, crates/core/src/markdown/section_merge.rs, crates/core/src/markdown/lines.rs, crates/core/src/markdown/tests/**, tests/vectors/markdown/**, wiki/pages/core/formats/markdown.md, wiki/pages/core/formats/markdown/** (if the page is split), wiki/pages/core/formats/README.md, wiki/pages/testing/probe-matrices.md (the "Known" blank-line line)]
wiki:
  - wiki/pages/testing/golden-vectors.md   # vectors are compared as bytes
  - wiki/pages/core/formats/text-and-whole-file.md   # the text handler's separator rules, for comparison
  - wiki/pages/development/rust-workspace.md   # clean-code rules for the edit planner
rounds: { review: 3/3, defect: 0/3 }
found_by: [TSK-006 reviewer]
approved_by: adam koc (chat, 2026-10-11 — "yes, fix the blank lines"; proposed markdown-merge-blank-lines-at-file-edges)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/formats/handler-pitfalls.md   # line endings and the offset-based edit plan TSK-006 fixed (closest model)
- wiki/pages/core/formats/markdown.md   # how sections and blank-line separators are inserted
- wiki/pages/development/golden-vectors.md   # byte-exact vectors, one per row

[reviewer, tester]
- wiki/pages/testing/probe-matrices.md   # the file-edge shapes (no final break, one line, empty, lone \r) to probe

## Goal
`markdown-merge` and `markdown-replace` set inserted text apart from what precedes it by exactly one blank line —
also when the file is empty, has one line, or its last line has no line break — so a merge adds no stray blank lines
and loses none of the fragment's own (ADR-006: change only what must change).

## Acceptance criteria
```gherkin
Scenario Outline: an inserted section is set apart by one blank line
  Given an existing Markdown file <file>
  When the fragment "## A\ny\n\n## B\nz\n" is combined with markdown-merge
  Then the result is <result>
  Examples:
    | file                       | result                              |
    | "## A\nx" (no final break) | "## A\nx\n\ny\n\n## B\nz\n"         |
    | "# T" (one line, no break) | "# T\n\n## A\ny\n\n## B\nz\n"       |
    | "" (empty)                 | "## A\ny\n\n## B\nz\n" (the fragment) |

Scenario: a preamble keeps its blank line in an empty file
  Given an empty existing file and the fragment "intro\n\n## A\ny\n"
  When they are combined with markdown-merge
  Then the result is the fragment, byte for byte

Scenario: several edits at one offset compose against each other
  Given a CRLF file ending in a lone "\r" ("## A\r\nx\r")
  When a fragment adds text to "## A" and a new section "## B"
  Then the result uses CRLF throughout, with exactly one blank line before "## B"

Scenario: markdown-replace follows the same spacing
  Given the same files as above
  When a fragment section replaces "## A" and adds "## B"
  Then exactly one blank line precedes "## B" and nothing outside the edits changes

Scenario: existing results stay as they are
  When the golden vectors that do not involve these edge shapes run
  Then their expected outputs are unchanged
```

## Constraints
- Golden vectors for every row and scenario; everything outside the edits byte-identical.
- If an existing vector's expected output changes, it must be one of the edge shapes above; list each in the
  Submission with the reason.
- `wiki/pages/core/formats/markdown.md` is at the 600-word limit: split it into a folder per `wiki/guidelines.md` if
  the change needs words there.

## Out of scope
- Line-ending style (TSK-006, done); TOML and plain text spacing.

## Testing notes
Compare bytes; the probe matrix in `wiki/pages/testing/probe-matrices.md` lists more shapes to try.

## Release notes
Markdown merges no longer add or drop a blank line at the start or end of a file.

## Log
- 2026-10-11: created by the Leader from proposed/markdown-merge-blank-lines-at-file-edges.md (owner: "yes, fix the
  blank lines"). Milestone 2; runs in parallel with TSK-022 (no shared files).
- 2026-10-11: librarian batch e5eede9/215562d set `wiki:` and Must read. Scope adds probe-matrices.md (remove its "Known" blank-line line). Dispatched to worker (worktree), in parallel with TSK-022.
- 2026-10-11: submission 30fe5a1 on task/TSK-024-markdown-blank-lines-at-edges. Worker's lines:
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — an offset-based edit plan must skip edits that start inside a replaced range, and the plan is the model for the apply loop (kept in `apply`)
  Wiki: must-read wiki/pages/core/formats/markdown.md — sections insert at the end of their parent's text, with one blank line between blocks (updated with the compose-against-output rule)
  Wiki: must-read wiki/pages/development/golden-vectors.md — a case is `operation` + `existing`/`fragment` + `expected`, compared byte for byte, so vectors with no final line break and an empty file work as written
  Wiki: must-read wiki/pages/testing/probe-matrices.md — the edge shapes (no final break, one line, empty, lone `\r`) to probe; replaced its "Known" blank-line item
  Wiki: updated wiki/pages/core/formats/markdown.md, wiki/pages/testing/probe-matrices.md
  Wiki: saved ~10 min (probe-matrices.md Known line pointed straight at the cause) | cost ~3 min (the 600-word limit)
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (4 blocking: list-joining moved to the output and changed results for ordinary files with a list-item preamble — 21 merge + 21 replace cases; `Edit::insert` takes 4 arguments; missing golden vectors (lone-`\r` CRLF, replace on each file, row 3); wiki trim dropped a fact. 2200-case probe vs main: no double blank lines left). Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — an offset-based plan sorted by start must skip edits inside a replaced range; `apply` still does this (the guard is unchanged).
  Wiki: must-read wiki/pages/core/formats/markdown.md — sections insert at the end of their parent with one blank line; a list item joins a list that ends the section (the rule behind item 1).
  Wiki: must-read wiki/pages/development/golden-vectors.md — vectors are compared byte for byte; `-text` in `.gitattributes` lets a vector hold a lone `\r` (item 3).
  Wiki: must-read wiki/pages/testing/probe-matrices.md — build the base commit's sources into a second probe and diff both outputs; that is how I found item 1.
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate setup), wiki/pages/development/rust-workspace.md (argument limit), wiki/guidelines.md (600-word split)
  Wiki: missing — no page warns that moving a decision from the untouched text to the output changes results for multi-edit shapes beyond the edge case being fixed
  Wiki: saved ~10 min (probe-matrices.md, the base-vs-branch diff recipe) | cost ~3 min (escaping `\n` in grep -F patterns over the probe output)
  Proposed: records/build/software-development-and-management/proposed/markdown-merge-into-blank-or-bom-only-file.md
- 2026-10-11: Leader decisions (within the owner's "fix the blank lines"): (1) a fragment's preamble (text before its first heading) is always set apart by exactly one blank line and never joins a list — section-body appends keep main's list-joining rule; both directions get a vector; (2) the proposed blank/BOM-only-file item is folded into this task (same "file edges" spacing; scope unchanged). Findings sent to the worker, review round 1/3.
- 2026-10-11: resubmission 6b7ae15 (4 blocking fixed; files empty in substance done; markdown.md split into markdown/{README,merge-and-replace,update}.md; toml.md link fixed). Worker's lines:
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — an edit plan skips edits that start inside a replaced range; `apply` keeps that guard
  Wiki: must-read wiki/pages/core/formats/markdown/README.md (was markdown.md) — the preamble goes to the end of the file, and the page is now split into a folder
  Wiki: must-read wiki/pages/development/golden-vectors.md — vector files are bytes compared byte for byte, so BOM, lone `\r` and empty files work as written
  Wiki: updated wiki/pages/core/formats/markdown/README.md, wiki/pages/core/formats/markdown/merge-and-replace.md, wiki/pages/core/formats/markdown/update.md, wiki/pages/core/formats/README.md, wiki/pages/core/formats/toml.md (link only)
  Wiki: updated wiki/pages/testing/probe-matrices.md (round 0, unchanged this round)
  Wiki: saved ~5 min (golden-vectors.md) | cost ~4 min (the shell refuses chained commands; I generated the vectors with a script in agents/worker/tmp-task/)
- 2026-10-11: Leader: toml.md link fix accepted (scope: keep links true). Dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: CHANGES REQUESTED (1 blocking: a fragment that adds nothing now erases a blank-only file — `"\r\n"` + `""` gives `""`. 2968-case probe vs main: otherwise only the intended changes; section-body list joining identical to main). Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — an offset-based plan must skip edits that start inside a replaced range; `apply` keeps that guard with `Range` (`edit.range.start < cursor`).
  Wiki: must-read wiki/pages/core/formats/markdown/README.md (was markdown.md) — Rule (ADR-006), only what must change changes; item 1 breaks it.
  Wiki: must-read wiki/pages/development/golden-vectors.md — vectors are compared byte for byte; I checked the BOM, lone-`\r` and empty vectors with `od -c`.
  Wiki: must-read wiki/pages/testing/probe-matrices.md — the base-vs-branch probe diff; this round I also grouped it by file and compared it with the round-1 output.
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crates), wiki/guidelines.md (folder README, 600 words)
  Wiki: missing — no page says a fragment that adds nothing must leave the file byte-identical, or that a fragment's BOM must not reach the file
  Wiki: saved ~10 min (probe-matrices.md, base-vs-branch recipe) | cost ~5 min (no python3 on the host for editing the probe source; I used the Edit tool)
  Proposed: records/build/software-development-and-management/proposed/markdown-fragment-bom-copied-into-file.md
- 2026-10-11: Leader decisions: item 1 is blocking — a fragment that adds nothing leaves any file byte-identical (vector `"\r\n"` + `""`). Items 2–3: do them. Item 4 (fragment BOM copied into the file) stays proposed, outside this task. Findings sent to the worker, review round 2/3 (next review is the last).
- 2026-10-11: resubmission 9ecdcf7 (blocking fixed; 2–3 done). Worker's lines:
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — an edit plan skips edits that start inside a replaced range; `apply` is unchanged and keeps that guard
  Wiki: must-read wiki/pages/core/formats/markdown/README.md — the rule that formatting is preserved and only what must change changes (the basis for finding 1); also updated for the `../toml.md` link
  Wiki: must-read wiki/pages/development/golden-vectors.md — vector files are bytes compared byte for byte, so an empty fragment file and a BOM-plus-CRLF file work as written
  Wiki: updated wiki/pages/core/formats/markdown/README.md, wiki/pages/core/formats/markdown/merge-and-replace.md
  Wiki: saved ~3 min (golden-vectors.md) | cost ~2 min (the shell refuses compound commands, so I edited files with Edit and generated the vectors with a script in agents/worker/tmp-task/)
- 2026-10-11: dispatched to reviewer, review round 3 (last).
- 2026-10-11: review round 3: PASS (3816-case probe vs main: only the edge shapes, the preamble rule and files empty in substance differ; the no-op return cannot hide a real change. Nit: a reused variable name). Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — the edit plan must skip edits that start inside a replaced range; `apply` is unchanged this round and keeps the guard.
  Wiki: must-read wiki/pages/core/formats/markdown/README.md — Rule (ADR-006), only what must change changes; the no-op return now upholds it for files empty in substance.
  Wiki: must-read wiki/pages/development/golden-vectors.md — vectors are compared byte for byte; I checked the 4 new vectors with `od -c`, including the empty fragment files.
  Wiki: must-read wiki/pages/testing/probe-matrices.md — the base-vs-branch probe diff, also compared with the previous round's output to isolate this round's change.
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crates)
  Wiki: saved ~10 min (probe-matrices.md, base-vs-branch recipe) | cost ~0 min
  Proposed: records/build/software-development-and-management/proposed/markdown-fragment-bom-copied-into-file.md (updated with the BOM-only fragment shape)
- 2026-10-11: merged into main; scripts/check.sh on main: all ok.
