---
id: TSK-023
title: Small core corrections — reserved literal variable names, one next-line helper, current crate docs
status: completed
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-023-small-core-corrections
depends_on: [TSK-011, TSK-008]
scope: [crates/core/src/library/variables.rs, crates/core/src/library/tests.rs, crates/core/src/library/mod.rs (doc comment), crates/core/src/lib.rs (doc comment), crates/core/src/markdown/outline.rs, crates/core/src/markdown/lines.rs, crates/core/src/markdown/tests/**, wiki/pages/core/library/template-toml.md, wiki/pages/core/rendering/README.md, wiki/pages/core/formats/markdown.md]
wiki:
  - wiki/pages/core/formats/handler-pitfalls.md   # edge shapes and the edit-plan guard for the next-line helper
  - wiki/pages/development/golden-vectors.md   # run vectors unchanged before and after the helper change
  - wiki/pages/development/rust-workspace.md   # crate doc comments, clean code, scripts
  - wiki/pages/testing/probe-matrices.md   # line-ending shapes if the helper change is probed
rounds: { review: 1/3, defect: 0/3 }
found_by: [TSK-011 reviewer, TSK-008 reviewer, TSK-011 worker]
approved_by: adam koc (standing approval for corrections, CLAUDE.md; proposed reserved-jinja-literal-variable-names, markdown-after-line-twice, golden-vectors-wiki-rendering-operations)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/library/template-toml.md   # variable-name rules and the flatten error to extend
- wiki/pages/core/formats/markdown.md   # sections, front matter and line handling the helper serves
- wiki/pages/core/rendering/README.md   # why these names are unreachable in a fragment

## Goal
Three small corrections found in review: every variable name `template.toml` accepts is usable in a fragment (the
rule TSK-011 set); the Markdown handler finds "the start of the next line" in one place; the crate docs describe what
the core does today.

## Acceptance criteria
```gherkin
Scenario: names a template cannot reach are refused
  Given a template whose [variables] names one of true, false, none, True, False, None or not
  When it is flattened
  Then it is refused with the same named, escaped error as the name "project"

Scenario: one helper for the start of the next line
  When a reader looks for the function that finds the start of the next line in crates/core/src/markdown/
  Then there is one such function, used by both the outline and front-matter stripping
  And all Markdown unit tests and golden vectors pass unchanged

Scenario: the crate docs are current
  When a reader opens the doc comments of crates/core/src/lib.rs and crates/core/src/library/mod.rs
  Then they describe merge types, the library model and rendering as built, and call nothing built "future work"
```

## Constraints
- Correction under the standing approval: no other behaviour changes; every existing test and vector passes unchanged.

## Out of scope
- Wiki pages outside the scope (the librarian updates `development/golden-vectors.md` and `rust-workspace.md`).
- Markdown blank lines at file edges (separate, needs the owner); rendering limits (before subscriptions).

## Testing notes
Unit tests for each reserved name; compare test and vector results before and after the helper change.

## Release notes
(internal) Variable names that Jinja reads as literals are refused; small tidy-ups.

## Log
- 2026-10-11: created by the Leader from three proposed corrections (standing approval). Milestone 2.
- 2026-10-11: librarian batch 86da468 set `wiki:` and Must read and did the wiki parts of the inbox items (golden-vectors rendering operations, rust-workspace members). Dispatched to worker (worktree).
- 2026-10-11: submission 278827d on task/TSK-023-small-core-corrections. Worker's lines:
  Wiki: must-read wiki/pages/core/library/template-toml.md — Variable names section: `InvalidVariable` names the variable, escaped
  Wiki: must-read wiki/pages/core/formats/markdown.md — front matter is skipped and the parser decides what it is (`strip_front_matter` in `lines.rs`)
  Wiki: must-read wiki/pages/core/rendering/README.md — `true`, `false`, `none`, `True`, `False`, `None` parse as literals and `not` is a syntax error, so such variables are unreachable
  Wiki: updated wiki/pages/core/library/template-toml.md, wiki/pages/core/rendering/README.md
  Wiki: also used crates/core/src/rendering/mod.rs (header doc), for the crate-docs wording only
  Wiki: saved ~5 min (rendering/README.md gave the exact list of unreachable names) | cost ~0 min
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: PASS (front-matter stripping byte-identical on 28 probe shapes; no test or vector changed. Non-blocking: scope line should say `library/tests/**`; two long wiki lines; "reserved for a built-in" wording loose for literals). Reviewer's lines:
  Wiki: must-read wiki/pages/core/library/template-toml.md — Variable names: a name must be an identifier and not reserved, otherwise `InvalidVariable` names it, escaped. The page is now 599 words.
  Wiki: must-read wiki/pages/core/formats/markdown.md — front matter is skipped and the parser decides what it is (`strip_front_matter` in `lines.rs`). Still true after the change.
  Wiki: must-read wiki/pages/core/rendering/README.md — `true`, `false`, `none`, `True`, `False`, `None` parse as literals and `not` is a syntax error, so such variables are unreachable. This matches the new `RESERVED_NAMES`.
  Wiki: read wiki/pages/testing/probe-matrices.md, wiki/pages/development/working-in-worktrees.md, .claude/rules/clean-code.md, .claude/rules/verification.md
  Wiki: missing — how pulldown-cmark places metadata-block offsets (written to agents/reviewer/pulldown-cmark-metadata-block-offsets.md for the librarian)
  Wiki: saved ~5 min (working-in-worktrees.md probe-crate recipe) | cost ~0 min
- 2026-10-11: merged into main; scripts/check.sh on main: all ok.
