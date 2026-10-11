---
id: TSK-003
title: Markdown handler — sections, section-merge, smart append, 3-way per section
status: submitted
requirement: REQ-001
release: 0.1
milestone: 1
branch: task/TSK-003-markdown-handler
depends_on: [TSK-002]
scope: [Cargo.toml, Cargo.lock, crates/core/src/formats/markdown/**, crates/core/src/formats/mod.rs, tests/vectors/markdown/**, wiki/pages/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, 2026-10-11)
---
## Must read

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

## Out of scope
- Front matter merging; Markdown inside other formats; rendering (TSK-006).

## Testing notes
Use a real-world shaped `CLAUDE.md` (sections with nested headings, lists, code fences) among the vectors.

## Release notes
Markdown files combine and update by heading section.

## Log
- 2026-10-11: created by the Leader (release plan 0.1, milestone 1, wave 3).
