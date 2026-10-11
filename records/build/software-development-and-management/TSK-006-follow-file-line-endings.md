---
id: TSK-006
title: Text and Markdown handlers follow the file's line endings
status: completed
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-006-follow-file-line-endings
depends_on: [TSK-008]
scope: [crates/core/src/text/**, crates/core/src/markdown/edits.rs, crates/core/src/markdown/section_merge.rs, crates/core/src/markdown/tests/** (new topic file + its registration line), crates/core/src/line_ending.rs (new, if shared), crates/core/src/lib.rs (registration line), tests/vectors/text/**, tests/vectors/markdown/**, wiki/pages/core/formats/**]
wiki:
  - wiki/pages/development/golden-vectors.md   # byte-exact CRLF vectors (text/append-crlf-keeps-line-endings is the model)
  - wiki/pages/testing/golden-vectors.md   # vectors are compared as bytes
  - wiki/pages/development/rust-workspace.md   # clean-code rules for a shared line_ending module
rounds: { review: 2/3, defect: 0/3 }
found_by: [TSK-002 reviewer, milestone-1 tester, TSK-005 reviewer]
approved_by: adam koc (chat, 2026-10-11 — "yes to all three"; proposed crlf-append-mixed-line-endings)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/formats/toml.md   # closest model: TOML already restores the file's line ending
- wiki/pages/core/formats/handler-pitfalls.md   # CRLF counting, normalizing before comparing, BOM
- wiki/pages/core/formats/text-and-whole-file.md   # append, append-unique, prepend and replace behaviour
- wiki/pages/core/formats/markdown.md   # where markdown-merge and markdown-replace insert text

## Goal
After any merge type, a text or Markdown file keeps one line-ending style — its own — whatever the fragment uses
(ADR-006: an apply changes only what it must). TOML already does this.

## Acceptance criteria
```gherkin
Scenario Outline: inserted text takes the file's line ending
  Given a <file style> <format> file and an <fragment style> fragment
  When they are combined with <merge type>
  Then every line of the result ends with the file's line ending
  Examples:
    | format     | file style | fragment style | merge type       |
    | plain text | CRLF       | LF             | append           |
    | plain text | CRLF       | LF             | append-unique    |
    | plain text | LF         | CRLF           | prepend          |
    | Markdown   | CRLF       | LF             | markdown-merge   |
    | Markdown   | CRLF       | LF             | markdown-replace |

Scenario: a CRLF file without a final line break gets a CRLF separator
  Given a CRLF text file whose last line has no line break
  When a fragment is appended
  Then the separator is CRLF

Scenario: replace keeps the fragment as it is
  Given a CRLF file and an LF fragment
  When they are combined with replace
  Then the result is the fragment's bytes, unchanged

Scenario: a file with no line break yet takes the fragment's style
  Given an existing file of one line without a line break, and a CRLF fragment
  When they are combined with append
  Then the result uses CRLF
```

## Constraints
- Golden vectors for every row (they compare bytes since TSK-009).
- Unit tests in a new topic file under `crates/core/src/markdown/tests/` (TSK-008 splits them); shared lines with
  TSK-007: the `mod` registration lines in `markdown/tests/` and `lib.rs` — the task merged second brings main in.
- A mixed file (both styles already) keeps the style of its first line break; say so in the wiki.

## Out of scope
- TOML (already done); 3-way update line endings; invalid content (TSK-007).

## Testing notes
Check bytes, not text; `cat -A` on a vector's expected file shows `^M$` for CRLF.

## Release notes
Text and Markdown files keep their own line endings when fragments are added.

## Log
- 2026-10-11: created by the Leader from proposed/crlf-append-mixed-line-endings.md (owner: "yes to all three"). Milestone 2, wave 4 (with TSK-007).
- 2026-10-11: librarian references batch 309ceb8 set `wiki:` and Must read.
- 2026-10-11: dispatched to worker (worktree) after TSK-008 merged, in parallel with the other wave-4 task.
- 2026-10-11: submission 6227ecb on task/TSK-006-follow-file-line-endings. Worker's lines:
  Wiki: must-read wiki/pages/core/formats/toml.md — TOML restores the file's CRLF after `toml_edit` writes `\n` (`toml/line_ending.rs`); I followed the same idea in a shared module.
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — normalize CRLF/LF the same way before comparing lines.
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — append, prepend and append-unique join blocks with a separator only when something follows; `replace` is the fragment's bytes.
  Wiki: must-read wiki/pages/core/formats/markdown.md — merge and replace work by planning edits against the untouched text, inserting blocks at section ends.
  Wiki: also used wiki/pages/development/golden-vectors.md, wiki/pages/testing/golden-vectors.md, wiki/pages/development/working-in-worktrees.md (the shell refuses chained commands, so I built the vectors with a script in tmp-task)
  Wiki: updated wiki/pages/core/formats/text-and-whole-file.md, markdown.md, handler-pitfalls.md (line-ending rule, mixed files, no-break files)
  Wiki: saved ~5 min (toml.md / handler-pitfalls.md — the TOML model and CRLF pitfalls pointed straight at the design)
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (1 blocking: `Merger::new` takes 4 arguments without `self`. Non-blocking: a trailing lone `\r` joined with CRLF gives `\r\r\n`; two copies of the conversion; ending computed for merge types that don't use it. Behaviour verified with a full probe matrix against main). Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/toml.md — TOML restores the file's CRLF after `toml_edit` writes `\n`; the new shared module follows the same idea for text and Markdown.
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — normalize CRLF and LF the same way before comparing lines; append-unique still matches across styles.
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — append, prepend and append-unique add a separator only when something follows, and `replace` is the fragment's bytes (probe confirmed).
  Wiki: must-read wiki/pages/core/formats/markdown.md — everything outside the edits stays byte-identical and a leading BOM stays first (probe confirmed).
  Wiki: also used wiki/pages/development/rust-workspace.md (rule 4 and clippy's limit of 4), wiki/pages/development/working-in-worktrees.md (probe crate recipe)
  Wiki: saved ~10 min (working-in-worktrees.md probe recipe; rust-workspace.md pointed straight at the 4-argument blind spot)
  Proposed: records/build/software-development-and-management/proposed/markdown-merge-blank-lines-at-file-edges.md
- 2026-10-11: Leader decision: joining never produces `\r\r\n` — no CR is added after a trailing lone `\r` (text join and Markdown compose); document it. Findings sent to the worker, review round 1/3.
- 2026-10-11: resubmission f4eba72 (blocking fixed; 2–4 done). Worker's lines:
  Wiki: must-read wiki/pages/core/formats/toml.md — TOML restores the file's CRLF on output (`toml/line_ending.rs`); the shared module follows that idea.
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — CRLF is one line ending in every handler, and an unrelated line must keep its ending.
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — `append`, `prepend` and `append-unique` add a separator only when something follows; `replace` is the fragment's bytes.
  Wiki: must-read wiki/pages/core/formats/markdown.md — `markdown-merge` and `markdown-replace` plan edits against the untouched text and insert blocks at section ends.
  Wiki: also used wiki/pages/development/rust-workspace.md (the 3-argument rule is not caught by clippy, per the review)
  Wiki: updated wiki/pages/core/formats/text-and-whole-file.md, wiki/pages/core/formats/markdown.md (lone `\r` is not a line break)
  Wiki: saved ~3 min (wiki/pages/development/working-in-worktrees.md — I already knew the shell refuses chained commands); cost ~2 min (markdown.md hit the 600-word limit, so I had to trim wording)
- 2026-10-11: dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: PASS (non-blocking: two edits at one offset after a trailing lone `\r` still give one bare `\n` — no worse than main, joined to proposed markdown-merge-blank-lines-at-file-edges; markdown.md should say outright that a mixed file keeps its first break's style → librarian). Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/toml.md — TOML restores the file's CRLF after `toml_edit` writes `\n`; the shared `line_ending.rs` follows the same idea.
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — a handler that writes new lines uses the file's ending, and an unrelated line keeps its own (probe: prefix and suffix unchanged).
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — a separator is added only when something follows, and `replace` is the fragment's bytes (probe: byte-exact).
  Wiki: must-read wiki/pages/core/formats/markdown.md — edits are planned against the untouched text, which is the root of item 1.
  Wiki: also used wiki/pages/development/rust-workspace.md (rule 4 and clippy's limit of 4), wiki/pages/development/working-in-worktrees.md (probe crate)
  Wiki: saved ~5 min (working-in-worktrees.md probe recipe; I reused the round-1 probe and diffed the outputs)
  Proposed: records/build/software-development-and-management/proposed/markdown-merge-blank-lines-at-file-edges.md (joined: added the lone-`\r` bare-`\n` symptom)
- 2026-10-11: main brought in by the worker (0af2249: lib.rs, both module lines kept); merged into main; scripts/check.sh on main: all ok.
