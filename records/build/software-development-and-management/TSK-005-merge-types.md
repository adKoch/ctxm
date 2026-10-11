---
id: TSK-005
title: Named, format-specific merge types (markdown-merge, markdown-replace, toml-merge, toml-override, …)
status: working
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-005-merge-types
depends_on: [TSK-002, TSK-003, TSK-004]
scope: [crates/core/**, crates/cli/**, tests/vectors/**, tests/e2e/** (only to follow renamed API and the `merge-type:` key; never change what a test checks), wiki/pages/**]
wiki:
  - wiki/pages/core/formats/markdown.md   # markdown-merge and markdown-replace come from section-merge and the marker
  - wiki/pages/core/formats/toml.md   # toml-merge and toml-override come from key-merge and overriding()
  - wiki/pages/core/formats/text-and-whole-file.md   # append-unique comes from skipping_duplicate_lines(); unsupported merge types
  - wiki/pages/core/history/update-and-unapply.md   # 3-way update must stay unchanged
  - wiki/pages/testing/golden-vectors.md   # what each merge type's vectors must show
  - wiki/pages/glossary/library-terms.md   # merge type; retired names
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (ADR-011, 2026-10-11)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/templates.md   # the ADR-011 catalogue, defaults and rules
- wiki/pages/core/formats/handler-pitfalls.md   # touches every handler: line endings, BOM, edit plans, edge shapes
- wiki/pages/development/golden-vectors.md   # vector layout and the `strategy:` key to rename to `merge-type:`

## Goal
A template chooses, per fragment, one named merge type that says exactly how the fragment lands in an existing file,
from a catalogue that fits each format's problems (ADR-011). Merge types replace the generic strategies, the
handler constructors for duplicate skipping and TOML override, and the `<!-- ctxm:replace -->` marker.

## Acceptance criteria
```gherkin
Scenario Outline: each merge type does what its name says
  Given an existing <format> file and a fragment
  When they are combined with <merge type>
  Then the result matches ADR-011's description of <merge type>, and everything it does not touch is unchanged
  Examples:
    | format     | merge type       |
    | any        | replace          |
    | any        | skip-if-exists   |
    | plain text | append           |
    | plain text | prepend          |
    | plain text | append-unique    |
    | Markdown   | markdown-merge   |
    | Markdown   | markdown-replace |
    | TOML       | toml-merge       |
    | TOML       | toml-override    |

Scenario: markdown-replace replaces matched sections and adds the rest
  Given a CLAUDE.md with "## Testing" holding text and a subsection, and a fragment with "## Testing" and "## Release"
  When they are combined with markdown-replace
  Then "## Testing" holds only the fragment's text, "## Release" is added, and every other section is byte-identical

Scenario: a merge type the format does not support is refused
  Given a TOML file and a fragment
  When they are combined with markdown-merge
  Then an error names the target and the merge type, and no content is produced

Scenario: a replace-marker line is ordinary text
  Given a Markdown fragment whose section starts with the line "<!-- ctxm:replace -->"
  When it is combined with markdown-merge
  Then that line is added as text and no file section is replaced

Scenario: two fragments for one target apply in order
  Given a CLAUDE.md, a fragment A for markdown-merge and a fragment B for markdown-replace
  When A is combined and then B is combined with A's result
  Then the result has A's additions in the sections B does not name, and only B's text in the sections B names
```

## Constraints
- Names and meanings exactly as in ADR-011's catalogue; defaults when none is set: Markdown → `markdown-merge`,
  TOML → `toml-merge`, anything else → skip and warn.
- Every merge type has golden vectors; vectors and their docs use the key `merge-type:` (the `strategy:` key is
  retired). Existing vectors keep what they check, renamed.
- The term in code, docs and wiki is "merge type"; `strategy`, `section-merge`, `key-merge` and the replace marker
  become retired names in the glossary.
- 3-way update behaviour (per section, per key, line fallback, conflicts) is unchanged.
- Dependencies: none expected; ADR-012 applies if one is needed.

## Out of scope
- `template.toml` parsing (TSK-010); reading or writing files; INI/JSON/YAML merge types.
- The four milestone-1 inbox items (separate tasks once approved).

## Testing notes
Each merge type is observable through golden vectors and the e2e tests; check that refused merge types produce no
content, and that a section named by `markdown-replace` loses its subsections too.

## Release notes
Merge types: each fragment says how it lands — markdown-merge, markdown-replace, toml-merge, toml-override,
append-unique and more.

## Log
- 2026-10-11: created by the Leader from ADR-011 (owner decision 2026-10-11). Milestone 2, wave 1.
- 2026-10-11: librarian references batch (with ADR-011/012 wiki update) set `wiki:` and Must read; flag: spans 3 areas, accepted (a rename plus new merge types).
- 2026-10-11: dispatched to worker (worktree), branch task/TSK-005-merge-types from main.
