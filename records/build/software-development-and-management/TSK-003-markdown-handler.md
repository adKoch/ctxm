---
id: TSK-003
title: Markdown handler — sections, section-merge, smart append, 3-way per section
status: completed
requirement: REQ-001
release: 0.1
milestone: 1
branch: task/TSK-003-markdown-handler
depends_on: [TSK-002]
scope: [Cargo.toml, Cargo.lock, crates/core/Cargo.toml, crates/core/src/lib.rs, crates/core/src/strategy.rs, crates/core/src/text/mod.rs (match arm), crates/core/src/whole_file/mod.rs (match arm), crates/core/src/markdown/**, crates/core/tests/vectors/operations.rs, tests/vectors/markdown/**, tests/vectors/README.md, wiki/pages/**]
wiki:
  - wiki/pages/core/formats/text-and-whole-file.md   # closest model: the handler TSK-002 finished
  - wiki/pages/core/history/update-and-unapply.md   # per-section then line-based 3-way on update
  - wiki/pages/testing/golden-vectors.md   # what vectors must show (what stays untouched)
  - wiki/pages/glossary/library-terms.md   # section (Markdown), strategy
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, 2026-10-11)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/formats/markdown.md   # the handler this task builds
- wiki/pages/core/formats/README.md   # handler interface from TSK-002 and handler rules
- wiki/pages/core/library/templates.md   # section-merge strategy and its default for Markdown
- wiki/pages/development/golden-vectors.md   # where and how vectors are laid out

## Goal
Markdown files — most of what `ctxm` manages, e.g. `CLAUDE.md` — combine by heading section, so a fragment can add
to or replace one section of a project's file without duplicating headings, and updates merge section by section
(ADR-006).

## Acceptance criteria
```gherkin
Scenario: a fragment's section is added into the matching heading
  Given a file with "## Testing" and a fragment with "## Testing" holding new lines
  When they are combined with section-merge
  Then the file has one "## Testing" section with its lines followed by the fragment's

Scenario: a section is replaced
  Given a file with "## Testing" and a fragment section "## Testing" marked to replace
  When they are combined
  Then that section holds only the fragment's text and every other section is unchanged

Scenario: new sections keep their place
  Given a fragment with a section the file does not have
  When they are combined with section-merge
  Then the section is added at the end of its parent heading, and the rest keeps its order and formatting

Scenario: headings inside code fences are text
  Given a file whose code block contains a line starting with "#"
  When it is combined with any fragment
  Then that line is not treated as a heading

Scenario: a 3-way update merges per section
  Given a local edit in one section and a new render that changed another section
  When the update merges them
  Then both changes are kept without a conflict
```

## Constraints
- Uses the handler interface from TSK-002; approved dependency: `pulldown-cmark`.
- Unchanged parts of a file stay byte-identical (formatting and blank lines kept).
- Every scenario is covered by golden vectors under `tests/vectors/markdown/`.
- Shared with the other wave-3 task (TSK-003/TSK-004), registration lines only: `Cargo.toml`, `Cargo.lock`,
  `crates/core/src/lib.rs`, `crates/core/src/strategy.rs` (one new variant each: `section-merge` / `key-merge`),
  `crates/core/tests/vectors/operations.rs`, `tests/vectors/README.md`. The task merged second brings `main` into its
  branch before review and keeps both sides.

## Out of scope
- Front matter merging; Markdown inside other formats; rendering (TSK-006).

## Testing notes
Use a real-world shaped `CLAUDE.md` (sections with nested headings, lists, code fences) among the vectors.

## Release notes
Markdown files combine and update by heading section.

## Log
- 2026-10-11: created by the Leader (release plan 0.1, milestone 1, wave 3).
- 2026-10-11: dispatched to worker (worktree), branch task/TSK-003-markdown-handler from main @ b0d35e0, in parallel with the other wave-3 task.
- 2026-10-11: Leader: scope corrected to the layout TSK-002 built (`crates/core/src/<format>/`, not `formats/`); shared registration lines declared.
- 2026-10-11: Leader: scope extended by the exhaustive-match arms its new `Strategy` variant forces in `crates/core/src/text/mod.rs` and `crates/core/src/whole_file/mod.rs` (one `UnsupportedStrategy` arm each; planning gap, shared with the other wave-3 task).
- 2026-10-11: submission 6d2b25d on task/TSK-003-markdown-handler. Worker's lines:
  Wiki: must-read wiki/pages/core/formats/markdown.md — design said section-merge is default for existing Markdown, per-section then line-based update, pulldown-cmark for heading offsets
  Wiki: must-read wiki/pages/core/formats/README.md — FormatHandler has `combine` and an overridable `merge`; handlers preserve formatting and need golden vectors
  Wiki: must-read wiki/pages/core/library/templates.md — with no strategy and an existing Markdown target the default is section-merge; section-merge is a Strategy name
  Wiki: must-read wiki/pages/development/golden-vectors.md — case layout (`operation`, inputs, `expected` or `expected-conflict`) and that operations.rs maps operation names
  Wiki: also used wiki/pages/core/formats/text-and-whole-file.md, wiki/pages/core/history/update-and-unapply.md, wiki/pages/testing/golden-vectors.md, wiki/pages/glossary/library-terms.md
  Wiki: updated wiki/pages/core/formats/markdown.md (full behaviour and marker syntax), wiki/pages/core/formats/README.md, wiki/pages/development/golden-vectors.md (new operations), wiki/pages/core/library/templates.md (status)
  Wiki: missing the replace-marker syntax for fragments was not in any page or the task; I defined it in markdown.md
  Wiki: saved ~5 min (markdown.md) | cost ~5 min (pulldown-cmark offset behaviour, found by reading the code and testing)
- 2026-10-11: open with the owner: the replace-marker syntax `<!-- ctxm:replace -->` (first line after a fragment heading).
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (2 blocking: overlapping edits make replaced text reappear; replace marker stripped from every line incl. code blocks. Non-blocking: BOM, fragment front matter, CRLF gaps, nits). Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/markdown.md — section-merge is the default for an existing Markdown target, and the update merges per section and then by lines; I checked the new marker and placement text against the code (items 4 and 6)
  Wiki: must-read wiki/pages/core/formats/README.md — Rule (ADR-006): handlers preserve formatting, and an apply changes only what it must (broken by item 1)
  Wiki: must-read wiki/pages/core/library/templates.md — section-merge is a strategy name, and `None` on an existing Markdown target defaults to it (`markdown/mod.rs:31` does this)
  Wiki: must-read wiki/pages/development/golden-vectors.md — `operations.rs` maps operation names, so I checked that `combine-markdown` and `three-way-merge-markdown` are registered and documented in both places
  Wiki: also used wiki/pages/core/formats/text-and-whole-file.md, tests/vectors/README.md
  Wiki: missing — no page says that offset-based edit plans must not overlap, or which Markdown edge shapes (BOM, CRLF, fragment front matter) a handler must handle
  Wiki: saved ~5 min (markdown.md: the expected behaviour in one place) | cost ~10 min (setting up a probe crate outside the workspace for the Nix shell)
- 2026-10-11: findings sent to the worker, review round 1/3.
- 2026-10-11: resubmission 190bedd (2 blocking fixed; 3–6, 8 fixed; 7 kept on purpose). Worker's lines:
  Wiki: must-read wiki/pages/core/formats/markdown.md — design said section-merge is default for existing Markdown, per-section then line-based update, pulldown-cmark for heading offsets
  Wiki: must-read wiki/pages/core/formats/README.md — FormatHandler has `combine` and an overridable `merge`; handlers preserve formatting and need golden vectors
  Wiki: must-read wiki/pages/core/library/templates.md — with no strategy and an existing Markdown target the default is section-merge; section-merge is a Strategy name
  Wiki: must-read wiki/pages/development/golden-vectors.md — case layout (`operation`, inputs, `expected` or `expected-conflict`) and that operations.rs maps operation names
  Wiki: updated wiki/pages/core/formats/markdown.md (marker rule, replace swallowing, front matter, CRLF), wiki/pages/development/golden-vectors.md (wrap)
  Wiki: saved ~3 min (markdown.md) | cost ~0 min
- 2026-10-11: TSK-004 merged first (5d9e489): worker brings main into the branch (shared registration lines) before review round 2.
- 2026-10-11: main brought in (merge 35ad254; shared lines resolved, one catch-all arm kept, Cargo.lock hand-merged and accepted by the build). Dispatched to reviewer, review round 2.
- 2026-10-11: review round 2 (fixes 190bedd + merge 35ad254): PASS (non-blocking: fragment starting with `---` + blank line loses its preamble → proposed; markdown.md stale CRLF line, marker wording, long lines → librarian). Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/markdown.md — the replace marker, front matter and CRLF rules; I checked each against the code (items 1–4)
  Wiki: must-read wiki/pages/core/formats/README.md — "text, whole-file, Markdown and TOML are built", with both table rows kept after the merge
  Wiki: must-read wiki/pages/core/library/templates.md — `None` on an existing Markdown target defaults to section-merge (unchanged by the merge)
  Wiki: must-read wiki/pages/development/golden-vectors.md — `operations.rs` maps operation names; I checked that all nine merged operations are listed there and in `tests/vectors/README.md`
  Wiki: missing — how to check a hand-merged Cargo.lock (`--locked --offline` in the dev shell, same sha1 before and after); I added it to my notes
  Wiki: saved ~5 min (the round-1 probe crate and cases were reused) | cost ~0 min
