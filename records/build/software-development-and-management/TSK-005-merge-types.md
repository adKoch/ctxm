---
id: TSK-005
title: Named, format-specific merge types (markdown-merge, markdown-replace, toml-merge, toml-override, …)
status: completed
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
rounds: { review: 1/3, defect: 0/3 }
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
- 2026-10-11: submission e1a1c07 on task/TSK-005-merge-types. Worker's lines:
  Wiki: must-read wiki/pages/core/library/templates.md — ADR-011 catalogue, the defaults, and "unsupported merge type is an error before anything is written"
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — the edit plan must drop edits inside a replaced range, which `markdown-replace` also needs; the CRLF, BOM and no-final-newline edge shapes
  Wiki: must-read wiki/pages/development/golden-vectors.md — case layout, the `operation` file keys, and that `operations.rs` maps `operation:` to core calls (the `strategy:` key becomes `merge-type:`)
  Wiki: read wiki/pages/core/formats/markdown.md, wiki/pages/core/formats/toml.md, wiki/pages/core/formats/text-and-whole-file.md, wiki/pages/glossary/library-terms.md, wiki/pages/testing/golden-vectors.md, wiki/pages/development/working-in-worktrees.md
  Wiki: updated wiki/pages/core/formats/{README,markdown,text-and-whole-file,toml,handler-pitfalls}.md, wiki/pages/core/library/templates.md, wiki/pages/glossary/library-terms.md, wiki/pages/development/golden-vectors.md, wiki/pages/testing/golden-vectors.md, wiki/pages/architecture/ports-and-adapters.md (descriptions only; I changed no rule lines, and removed the "TSK-005 replaces this" notes)
  Wiki: missing — the worktree shell refuses compound commands (`a && b`, heredoc plus another command) and also `sed`/`xargs` with a glob or a computed argument; `find ... -exec sed -i ... {} +` works. `working-in-worktrees.md` covers chaining but not these cases.
  Wiki: saved ~10 min (golden-vectors.md development page: operation and key names), cost ~8 min (retrying compound shell commands the worktree refuses)
- 2026-10-11: Leader: Markdown refusing append/prepend follows ADR-011's catalogue literally (they are listed for plain text only); accepted. CLAUDE.md's `strategy` line fixed by the Leader (process file). Dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: PASS (non-blocking: private module still named `section_merge`; `merge_keys` needs no `self`; non-UTF-8 Markdown under markdown-replace silently appends → added to proposed handler-error-for-invalid-content; LF fragment in CRLF Markdown → joined proposed crlf item; long lines in testing/golden-vectors.md). Reviewer's lines:
  Wiki: must-read wiki/pages/core/library/templates.md — I used the ADR-011 catalogue and "a merge type the handler lacks is an error before anything is written" to check each handler's supported set and its refusals.
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — I used "a replaced range drops the edits planned inside it" to check that markdown-replace still relies on the `EditPlan::apply` guard and that a vector exercises it, plus its CRLF, BOM and no-final-newline edge shapes for the probe.
  Wiki: must-read wiki/pages/development/golden-vectors.md — I used the `operation` file keys and that `operations.rs` maps `operation:` to core calls to check the `merge-type:` key rename and the two removed operations.
  Wiki: read wiki/pages/development/working-in-worktrees.md (probe-crate recipe), wiki/pages/core/formats/markdown.md, toml.md, text-and-whole-file.md, testing/golden-vectors.md, glossary/library-terms.md (diffs)
  Wiki: missing — working-in-worktrees.md does not give the probe-crate command line: `nix develop <worktree> --command env CARGO_TARGET_DIR=$PWD/target cargo run --offline -q`, with a path dependency on `crates/core`. Noted in agents/reviewer/probe-crate-from-reviewer-shell.md.
  Wiki: saved ~5 min (working-in-worktrees.md, probe-crate recipe) | cost ~2 min (exact nix/cargo invocation for the probe)
  Proposed: crlf-append-mixed-line-endings.md (joined)
- 2026-10-11: merged into main; scripts/check.sh on main: all ok.
