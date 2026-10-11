---
id: TSK-029
title: Small corrections — one escaping function, BOM-only text appends, two stronger tests
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-029-small-corrections-2
depends_on: [TSK-013, TSK-027]
scope: [crates/core/src/lib.rs (one export line), crates/core/src/library/mod.rs, crates/core/src/library/paths.rs, crates/core/src/library/flattened.rs, crates/core/src/rendering/error.rs, crates/core/src/library/tests/**, crates/core/src/rendering/tests/**, crates/core/src/text/**, crates/cli/src/escape.rs (removed), crates/cli/src/**/*.rs (callers only), crates/library-git/src/tests/**, tests/vectors/text/**, tests/e2e/tests/cli_*.rs (only to follow the escape grammar), docs/cli.md, wiki/pages/cli/output-and-exit-codes.md, wiki/pages/core/formats/text-and-whole-file.md, wiki/pages/testing/git-writer-probes.md]
wiki:
  - wiki/pages/testing/probes/cli-binary-probes.md   # probing preview against porcelain with the same value
  - wiki/pages/core/library/template-toml.md   # canonical forms of names and paths
  - wiki/pages/testing/git-writer-probes.md   # the writer tests TSK-029 strengthens (staged path, index race)
  - wiki/pages/testing/probe-matrices.md   # BOM and line-ending matrices for the text handler
  - wiki/pages/core/formats/handler-pitfalls.md   # byte cases in handlers
  - wiki/pages/development/golden-vectors.md   # adding the BOM-only append vector
  - wiki/pages/testing/probes/README.md   # index of probe pages
rounds: { review: 2/3, defect: 0/3 }
found_by: [TSK-027 reviewer, TSK-026 reviewer, TSK-025 reviewer, TSK-022 reviewer]
approved_by: adam koc (standing approval for corrections; the BOM-only append under the owner's "fix the blank lines" / ADR-014 decision 6)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/cli/output-and-exit-codes.md   # how template text is escaped and printed today (the copy being removed)
- wiki/pages/core/formats/text-and-whole-file.md   # text merge types: append, append-unique, BOM handling
[worker]
- wiki/pages/testing/probes/bom-probes.md   # strip the BOM on both sides; matrix of files and fragments
[reviewer, tester]
- wiki/pages/testing/probes/mutation-and-mode-probes.md   # prove each strengthened test fails on the old code

## Goal
Four small corrections from reviews: template-supplied text is escaped by one function in the core, used by every
caller, so the `show` preview and `--porcelain` output never disagree (ADR-014 §4); a text file holding only a BOM
is empty in substance for `append` and `append-unique`, as it already is for `prepend` and Markdown; and two tests are
made strong enough to catch the bugs they guard.

## Acceptance criteria
```gherkin
Scenario: the preview and the porcelain output escape the same text the same way
  Given a template variable whose value holds a quote, an apostrophe, a backslash, a control and an invisible character
  When `ctxm show` and `ctxm --porcelain show` print it
  Then both print the same escaped text, there is one escaping function in the workspace, and docs/cli.md describes
    its grammar exactly

Scenario: appending to a file that holds only a BOM
  Given the text file "\u{feff}" and the fragment "b\n"
  When they are combined with append or append-unique
  Then the result is "\u{feff}b\n"

Scenario: the staged-path refusal test proves the index check
  Given the test for a path staged elsewhere after the index was loaded
  When it runs against code without the fresh-index occupancy check
  Then it fails (the staged file is removed from disk after staging, so only the index can refuse the copy)

Scenario: the executable-mode test catches a forced 0o755
  Given the on-disk mode test of a copy
  When the code forces 0o755 instead of following the umask
  Then it fails at umask 077 (each executable is compared with a plain sibling: mode(exe) == mode(plain) | (mode(plain) & 0o444) >> 2)
```

## Constraints
- Correction: no other behaviour change. The escape grammar becomes the core's; if it differs from today's porcelain
  (e.g. `'`), the porcelain docs and tests follow the core, and the Submission lists every difference.
- Every existing vector passes unchanged; new vector for the BOM-only append.

## Out of scope
- Rendering limits; the 3-way update's BOM handling (TSK-015).

## Testing notes
Show that each strengthened test fails on the old code (mutation probe, one construct per case).

## Release notes
(internal) One escaping function; a BOM-only text file no longer gains an empty first line.

## Log
- 2026-10-11: created by the Leader from four proposed items (export-core-escaping, text-append-onto-bom-only-file,
  staged-path-copy-test-isolate-index, executable-mode-test-compares-siblings). Milestone 3, wave 2 with TSK-028.
- 2026-10-11: librarian batch 8a6d850 set `wiki:` and Must read. Dispatched to worker (worktree), wave 2 in parallel.
- 2026-10-11: work interrupted by the owner's quota stop; worker resumed. Submission ea9d3db on
  task/TSK-029-small-corrections-2. Worker's lines:
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — the CLI kept a private copy of the escaping because the core's was private; ADR-014 requires template text to be printed escaped, in preview and porcelain alike.
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — append, prepend and append-unique drop the fragment's BOM; the file's own BOM is kept first and is not counted as content when matching lines.
  Wiki: must-read wiki/pages/testing/probes/bom-probes.md — a BOM is stripped on both sides, and the matrix of files and fragments includes the BOM-only file.
  Wiki: also used wiki/pages/testing/git-writer-probes.md (staged-path case needs the file removed from disk; umask 022/002/077 for mode tests), wiki/pages/development/working-in-worktrees.md (one command per call; tmp-task).
  Wiki: updated wiki/pages/cli/output-and-exit-codes.md, wiki/pages/core/formats/text-and-whole-file.md, wiki/pages/testing/git-writer-probes.md, docs/cli.md
  Wiki: saved ~5 min (git-writer-probes.md: it already said to remove the staged file from disk) | cost ~8 min (finding out that the dev shell resets the umask, then a nix-develop wrapper script)
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (blocking: variable values in the `show` preview (`flattened.rs`) and
  fragment names in render errors (`rendering/error.rs`) are still escaped outside `escaped`, both outside scope;
  non-blocking: the "invisible characters now escaped" claim is false on rustc 1.95 — `{:?}` already escaped them,
  so no security tightening and none in the release notes; import grouping and a long doc line). Reviewer's lines:
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — Rule (ADR-014): template-supplied text is always printed escaped; the page now claims the core's `escaped` is the only escaping function, which finding 1 contradicts.
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — append, prepend and append-unique drop the fragment's BOM, and prepend keeps the file's BOM first; I used this to check that the `join` change cannot affect prepend.
  Wiki: must-read wiki/pages/testing/probes/mutation-and-mode-probes.md — compare an executable with a plain sibling (`exec == plain | (plain & 0o444) >> 2`); git-archive mutants with one target dir per mutation.
  Wiki: also used wiki/pages/testing/git-writer-probes.md (umask 022/002/077)
  Wiki: missing — that `{:?}` on str, `char::escape_debug` and `str::escape_debug` differ only in `'` and in grapheme-extended handling (note saved in /home/adam/projects/context-manager/agents/reviewer/escaping-debug-equivalence.md)
  Wiki: saved ~5 min (mutation-and-mode-probes.md) | cost ~5 min (whether `{:?}` lets invisible characters through)
- 2026-10-11: Leader: scope extended (within the task's goal; no overlap with TSK-028) to
  `crates/core/src/library/flattened.rs`, `crates/core/src/rendering/error.rs` and the core library/rendering unit
  tests, so the criterion "one escaping function in the workspace" stands as written. Back to the worker, round 2/3.
- 2026-10-11: round 2 submission e0cab04 (all three findings fixed; worker notes `copy/fragments.rs:76` formats a
  file name with `{file:?}`, not template-supplied, left alone). Worker's lines:
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — Output rule: template-supplied text is always escaped; the page's escaping bullet is the one I corrected.
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — append, prepend and append-unique drop the fragment's BOM; a BOM-only file is now treated as empty for append and append-unique.
  Wiki: must-read wiki/pages/testing/probes/bom-probes.md — the BOM is stripped on both sides; the matrix covers the BOM-only file.
  Wiki: updated wiki/pages/cli/output-and-exit-codes.md
  Wiki: saved ~2 min (output-and-exit-codes.md) | cost ~0 min
- 2026-10-11: dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: PASS (non-blocking: library-git error messages and `copy/fragments.rs:76` still escape
  library names with `{:?}`, which differs from `escaped` only for non-UTF-8 paths → proposed; a long wiki line).
  Reviewer's lines:
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — Rule (ADR-014): template-supplied text is always printed escaped; its escaping bullet now names the preview's variable values and `RenderError` as callers of `escaped`.
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — a file holding only a BOM is empty in substance for append and append-unique; nothing in round 2 changed the text handler.
  Wiki: must-read wiki/pages/testing/probes/mutation-and-mode-probes.md — prove that each strengthened test fails on the old code; I checked the new escaping test against the round-1 code by its output.
  Wiki: also used /home/adam/projects/context-manager/agents/reviewer/escaping-debug-equivalence.md (my round-1 note: `{:?}` on str equals `escaped`)
  Wiki: saved ~5 min (escaping-debug-equivalence.md note) | cost ~0 min
  Proposed: records/build/software-development-and-management/proposed/library-git-debug-escaping.md
