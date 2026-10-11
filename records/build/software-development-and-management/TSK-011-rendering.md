---
id: TSK-011
title: Rendering — MiniJinja for opt-in fragments, variable precedence, built-ins
status: completed
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-011-rendering
depends_on: [TSK-010]
scope: [Cargo.toml, Cargo.lock, crates/core/Cargo.toml, crates/core/src/lib.rs (registration line), crates/core/src/rendering/**, tests/vectors/rendering/**, crates/core/tests/vectors/operations.rs (rendering operations only), tests/vectors/README.md, wiki/pages/core/rendering/**, wiki/pages/glossary/**, crates/core/src/library/manifest.rs, crates/core/src/library/error.rs, crates/core/src/library/variables.rs, crates/core/src/library/mod.rs, crates/core/src/library/tests.rs, crates/core/src/library/tests/**, tests/fixtures/library/**, wiki/pages/core/library/template-toml.md]
wiki:
  - wiki/pages/development/golden-vectors.md   # vector layout and operations.rs: adding the rendering operations
  - wiki/pages/testing/golden-vectors.md   # when vectors are required; not-opted-in case as a vector
  - wiki/pages/core/formats/handler-pitfalls.md   # non-UTF-8 and byte-for-byte cases
  - wiki/pages/core/library/templates.md   # fragments, target paths, merge types around the render step
  - wiki/pages/core/history/update-and-unapply.md   # render first, then 3-way merge on rendered text
  - wiki/pages/development/rust-workspace.md   # workspace dependency for minijinja (ADR-012)
  - wiki/pages/glossary/library-terms.md   # variables, flattened
  - wiki/pages/glossary/project-terms.md   # rendered, lock
rounds: { review: 2/3, defect: 1/3 }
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
- 2026-10-11: review round 1: CHANGES REQUESTED (1 blocking: MiniJinja auto-escapes by fragment name, so `.html`/`.xml` fragments get HTML-escaped values. Non-blocking: no time/memory bound → proposed rendering-resource-limits (must land before subscriptions); non-identifier variable names unreachable → proposed; `.j2` must be carried into TSK-013; missing doc comments). Reviewer's lines:
  Dependency: minijinja 2.24.0 — accepted (ADR-007's engine; default-features off with `builtins` + `serde`; `multi_template`, `loader`, `macros`, `debug`, `json` off; only memo-map added; Apache-2.0; no native build; below ADR-012's owner bar; optional `fuel` later).
  Wiki: must-read wiki/pages/core/library/template-toml.md — flatten gives `render` and merged variables (outer wins); variable names are unrestricted, with `test-command` as the example (led to item 3)
  Wiki: must-read wiki/pages/core/rendering/README.md — ADR-007 rules: opt-in, render then merge, precedence with project values last, per-fragment errors
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate recipe, one command per call), ADR-007, ADR-008, ADR-012, .claude/rules/clean-code.md, .claude/rules/verification.md
  Wiki: missing MiniJinja auto-escape by template name and resource bounds (written to agents/reviewer/minijinja-rendering-probes.md)
  Wiki: saved ~5 min (working-in-worktrees.md probe recipe) | cost ~3 min (finding where MiniJinja picks auto-escape: `defaults.rs` `default_auto_escape_callback`)
  Proposed: records/build/software-development-and-management/proposed/rendering-resource-limits.md
  Proposed: records/build/software-development-and-management/proposed/template-variable-names-unreachable-in-rendering.md
- 2026-10-11: Leader decisions: item 3 handled here — variable names in `template.toml` must be identifiers (`[A-Za-z_][A-Za-z0-9_]*`), refused at flatten with a named error; scope extended to the library manifest/error/tests, fixtures and template-toml.md (fix the `test-command` example). Item 2 stays proposed and is a blocker for the subscriptions task. Item 4: `.j2` carried into TSK-013. Findings sent to the worker, review round 1/3.
- 2026-10-11: resubmission 228866d (blocking fixed; 3, 5 done; 2, 4 per Leader). Worker's lines:
  Wiki: must-read wiki/pages/core/library/template-toml.md — flatten returns entries with `render` and merged variables, and errors name the template with escaped names; I added the variable-name rule there.
  Wiki: must-read wiki/pages/core/rendering/README.md — ADR-007 rules (opt-in, render then merge, precedence, per-fragment errors); updated with the escaping and variable-name rules.
  Wiki: must-read wiki/pages/development/golden-vectors.md — vectors live in `tests/vectors/<format>/<case>/`; unchanged this round.
  Wiki: updated wiki/pages/core/rendering/README.md
  Wiki: updated wiki/pages/core/library/template-toml.md
  Wiki: also used wiki/pages/development/working-in-worktrees.md (one command per shell call)
  Wiki: saved ~3 min (core/rendering/README.md) | cost ~4 min (checking which wiki word limit the template-toml page had; trimmed it to 600)
  Dependency: minijinja 2.24.0 — accepted by the review; unchanged this round.
- 2026-10-11: dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: PASS (non-blocking: Jinja literal names `true/false/none/True/False/None` and `not` are identifiers a template cannot reach → proposed; project values must follow the identifier rule → TSK-013 criterion; scope line widened to the files the decision needed). Reviewer's lines:
  Dependency: minijinja 2.24.0 — accepted (unchanged from round 1). It is ADR-007's engine, with default features off and only `builtins` and `serde` on. The only new transitive crate is memo-map; licence Apache-2.0; no native build; below ADR-012's owner bar.
  Wiki: must-read wiki/pages/core/library/template-toml.md — names are now `[A-Za-z_][A-Za-z0-9_]*` and not `project`, refused at parse with `InvalidVariable`; errors name the template with names escaped
  Wiki: must-read wiki/pages/core/rendering/README.md — ADR-007 rules (opt-in, render then merge, precedence with project values last, per-fragment errors); now also states that auto-escaping is off
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate recipe), wiki/guidelines.md (600-word page limit), agents/reviewer/minijinja-rendering-probes.md (my round-1 probes, updated with the reserved-literal finding)
  Wiki: missing Jinja literal and keyword names that shadow variables (`true`, `none`, `not` …); added to agents/reviewer/minijinja-rendering-probes.md
  Wiki: saved ~10 min (my round-1 probe notes and crate, reused) | cost ~1 min (checking the template-toml trim against the word limit)
- 2026-10-11: merged into main; scripts/check.sh on main: all ok.
- 2026-10-11: milestone 2 test: DEF-001 (`debug()` renders a dump of the context). Sent to a worker as a fix task, defect round 1/3.
- 2026-10-11: DEF-001 fix 45820f7 on task/TSK-011-fix-debug (allow-list of engine globals: range, dict, namespace; `debug` and anything unlisted refused; the ignored e2e test now runs). Worker's lines:
  Wiki: must-read — the task item is not in my dispatch, so I used the rendering README instead (its "Safety" section: unknown function is an error)
  Wiki: updated wiki/pages/core/rendering/README.md (allow-list described; `debug()` marked as removed by it, so the page is now correct)
  Wiki: saved ~0 min | cost ~0 min
- 2026-10-11: dispatched to reviewer (fix review).
- 2026-10-11: DEF-001 fix review: code passes (88-case probe: only range, dict, namespace reachable; filters/tests cannot read the context); CHANGES REQUESTED for the missing `Wiki: must-read` lines (the dispatch did point to the task item; the worker missed it). Nits: a const between `use` groups; two long wiki lines. Reviewer explained the earlier miss: its probe case combined `debug()` with `{{ env }}`, whose error hid that `debug()` rendered. Reviewer's lines:
  Dependency: none new (minijinja 2.24.0 unchanged, accepted in round 1).
  Wiki: must-read wiki/pages/core/library/template-toml.md — flatten gives `render` and merged variables; variable names are identifiers, not `project` (the probe context follows this)
  Wiki: must-read wiki/pages/core/rendering/README.md — the safety section now names the allow-list (`range`, `dict`, `namespace`); its earlier "`debug()` is unknown" line came from my round-1 note
  Wiki: read records/build/service-validation-and-testing/DEF-001-rendering-debug-function-dumps-context.md, wiki/pages/development/working-in-worktrees.md (probe crate recipe)
  Wiki: caused wiki/pages/core/rendering/README.md "`debug()` … unknown" (from my round-1 probe note; lesson in agents/reviewer/probe-one-construct-per-case.md)
  Wiki: missing "probe one construct per case; check the error names it" for reviewers and testers (in agents/reviewer/probe-one-construct-per-case.md for the librarian)
  Wiki: saved ~5 min (working-in-worktrees.md probe recipe) | cost ~5 min (tracing why `debug` existed with the `debug` feature off: it is registered by `builtins`)
- 2026-10-11: fix addendum 632f86c (const after uses; wiki rewrap — the reviewer's nits, checked by the Leader as style-only) with the worker's must-read lines:
  Wiki: must-read wiki/pages/core/library/template-toml.md — flatten returns entries with the `render` flag and the merged variables; its errors name the fragment or entry.
  Wiki: must-read wiki/pages/core/rendering/README.md — the ADR-007 rules (opt-in, render then merge, precedence, per-fragment errors) and the "Safety" section, which says an unknown function is an error.
  Wiki: must-read wiki/pages/development/golden-vectors.md — rendering vectors use the operations `render-opted-in` and `render-not-opted-in`, under `tests/vectors/rendering/`; this fix needed no vector, since errors have no vector outcome.
- 2026-10-11: DEF-001 fix merged into main; scripts/check.sh on main: all ok. Retest at the next milestone test.
