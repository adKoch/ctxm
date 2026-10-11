---
id: TSK-011
title: Rendering — MiniJinja for opt-in fragments, variable precedence, built-ins
status: working
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-011-rendering
depends_on: [TSK-010]
scope: [Cargo.toml, Cargo.lock, crates/core/Cargo.toml, crates/core/src/lib.rs (registration line), crates/core/src/rendering/**, tests/vectors/rendering/**, crates/core/tests/vectors/operations.rs (rendering operations only), tests/vectors/README.md, wiki/pages/core/rendering/**, wiki/pages/glossary/**]
wiki:
  - wiki/pages/development/golden-vectors.md   # vector layout and operations.rs: adding the rendering operations
  - wiki/pages/testing/golden-vectors.md   # when vectors are required; not-opted-in case as a vector
  - wiki/pages/core/formats/handler-pitfalls.md   # non-UTF-8 and byte-for-byte cases
  - wiki/pages/core/library/templates.md   # fragments, target paths, merge types around the render step
  - wiki/pages/core/history/update-and-unapply.md   # render first, then 3-way merge on rendered text
  - wiki/pages/development/rust-workspace.md   # workspace dependency for minijinja (ADR-012)
  - wiki/pages/glossary/library-terms.md   # variables, flattened
  - wiki/pages/glossary/project-terms.md   # rendered, lock
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 2)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/template-toml.md   # closest model: flatten returns entries with `render` and the merged variables; error style
- wiki/pages/core/rendering/README.md   # ADR-007 rules: opt-in, render then merge, precedence, per-fragment errors
[worker]
- wiki/pages/development/golden-vectors.md   # rendering vectors under tests/vectors/rendering/

## Goal
A fragment marked for rendering has its variables filled in before it is merged, with values taken in a fixed
order of precedence, and any rendering problem is reported per fragment before anything is written (ADR-007).
Fragments not marked for rendering pass through byte for byte, `{{ }}` included.

## Acceptance criteria
```gherkin
Scenario: an opted-in fragment is rendered
  Given a fragment marked `render = true` containing "Project: {{ project.name }}, lang: {{ lang }}"
  And the flattened template's variables give lang = "rust", and the project's name is "ctxm"
  When it is rendered
  Then the text is "Project: ctxm, lang: rust"

Scenario: a fragment not opted in is untouched
  Given a fragment without `render = true` containing "${{ github.sha }}" and "{% raw %}"
  When it goes through rendering
  Then its bytes are unchanged

Scenario: project values win over template defaults
  Given a template default lang = "rust" and a project value lang = "go"
  When an opted-in fragment using {{ lang }} is rendered
  Then it says "go"

Scenario: a rendering problem is reported per fragment
  Given an opted-in fragment that uses an undefined variable, and another with a syntax error
  When they are rendered
  Then each error names the fragment and the problem (with line), and no rendered output is produced for them

Scenario: rendering cannot reach outside its inputs
  Given an opted-in fragment that tries to include or import another template, or call an unknown function
  When it is rendered
  Then it is refused with an error naming the fragment
```

## Constraints
- Pure core: rendering takes the fragment text, the variables and the built-ins; no filesystem, environment or
  network access from templates (no loader; undefined variables are errors, not empty strings).
- Built-ins per ADR-007: `project.name`, `project.path` (given by the caller). Precedence: template defaults (already
  merged by flattening, outer wins) < project values.
- Non-UTF-8 fragment marked for rendering → a specific error, nothing produced.
- Dependency: `minijinja` (ADR-007, listed in the v0.1 plan); ADR-012 applies (minimal features).
- Golden vectors for rendering under `tests/vectors/rendering/`.

## Out of scope
- Where project values are stored (`.ctxm/ctxm.lock`, TSK-013); `.j2` suffix detection (decide and document if
  trivial, otherwise leave to TSK-013); applying to files.

## Testing notes
Use a GitHub Actions workflow fragment (full of `${{ }}`) as the not-opted-in case.

## Release notes
Fragments can opt into variables ({{ project.name }} and template variables), rendered safely before merging.

## Log
- 2026-10-11: created by the Leader (release plan 0.1, milestone 2). Can run in parallel with TSK-012.
- 2026-10-11: librarian references batch 9009bb0 set `wiki:` and Must read.
- 2026-10-11: dispatched to worker (worktree), in parallel with the other task of this pair.
- 2026-10-11: submission b1021a4 on task/TSK-011-rendering. Worker's lines:
  Wiki: must-read wiki/pages/core/library/template-toml.md — flatten returns entries with the `render` flag and the merged variables (outer template wins); the error style is one named, escaped message per problem.
  Wiki: must-read wiki/pages/core/rendering/README.md — the ADR-007 rules: opt-in, render then merge, precedence, per-fragment errors.
  Wiki: must-read wiki/pages/development/golden-vectors.md — vectors live in `tests/vectors/<format>/<case>/`, and `operations.rs` maps `operation:` to calls; binary cases are named `binary-*`.
  Wiki: updated wiki/pages/core/rendering/README.md (design, safety settings, `.j2` left to TSK-013)
  Wiki: updated tests/vectors/README.md (rendering operation names)
  Wiki: also used wiki/pages/development/working-in-worktrees.md (single-command shell rule)
  Wiki: missing the golden-vectors page's rendering operations, filed as Proposed
  Wiki: saved ~5 min (core/rendering/README.md, ADR rules) | cost ~3 min (minijinja `Environment::new` needing the `serde` feature to avoid the deprecation lint error; not documented anywhere before, now in the rendering page)
  Dependency: minijinja 2.24.0 — templating engine required by ADR-007 — alternatives are the ones ADR-007 rejected (Askama, Tera, Handlebars) — `default-features = false, features = ["builtins", "serde"]`. Transitive: memo-map 0.3.4 (new) and serde (already in the workspace). No other new crates; license Apache-2.0; small build impact (about 17s full build). `serde` is required: without it `Environment::new` is deprecated and clippy `-D warnings` fails. `multi_template` and `loader` are deliberately off.
  Proposed: records/build/software-development-and-management/proposed/golden-vectors-wiki-rendering-operations.md
- 2026-10-11: dispatched to reviewer, review round 1.
