---
covers: [crates/core/src/update/scope.rs, crates/core/src/update/targets.rs, crates/core/src/update/pinned.rs, crates/core/src/update/tests/pin_support.rs, crates/core/src/update/tests/pins.rs, crates/core/src/update/tests/pin_refusals.rs]
reviewed: 2026-11-28
---
# Updating with pins

Which templates an update moves, to which pin, how each is read and how a move to an older version is marked (behaviours `update-one-template`, `pin-template-to-commit`; `whole.md`).

- **Rule (REQ-010 §2.6, A1.3 j):** `update` moves every template to its latest version; `update <template>` only that one; with a version named, to that version.
- **Rule (REQ-010 A1.3, h):** an older version may be named; the plan marks the template's line as a downgrade, and the normal question stays the only confirmation.
- **Rule (REQ-010 A1.4, D7/Q1 c):** a template can move to a commit pin and from one; a template never released is pinned to the commit the library is opened at, which is what a 0.7 commit lock's first update does.

## The request
`plan_update(library, project, &request)` is `plan_scoped_update` with `UpdateScope::Every`. `ScopedUpdate { request, scope }` names the scope: `Every`, or `Only(UpdateTo)` for `request.template`, with `UpdateTo::Latest`, `Version(v)` or `Commit(id)`. `request.commit` is the commit the library store is opened at.

## The pins chosen (`targets.rs`)
`choose` gives `Chosen { pins, downgrades }` before any file is planned; `Recording::Update(Chosen)` records them (`Recording::pins_after`).
- `Latest`: the first of `Releases::of_template`, as `Version { version, commit }` with the commit the release names; none, `Commit(request.commit)`.
- `Version(v)`: that release; none is `UnknownVersion`.
- `Commit(text)`: `ReleaseStore::open_commit` resolves it and the pin records its full id; a branch, a tag or a revision, or a commit the library lacks, is `UnknownCommit`; an ambiguous abbreviation is `Commit`.
- A template not moved keeps its pin, after `check_version_pins`: a release that moved is `UpdateError::Pin`.
- A `Downgrade { template, from, to }` is a move between two versions to one later in the order (`latest_first`); a move from or to a commit pin names none. `UpdatePlan::downgrades()` lists them; `Downgrade::name()` is the mark word `downgrade` (`words.rs`).

## Reading each template (`pinned.rs`)
`listed_at` turns the pins after into `Listed` templates for `flatten_listed_with_own` and `Writers`: a pin at the commit the library is opened at reads `Now`; a version `ReadFrom::at_version`; another commit `ReadFrom::Commit`. A template taken out reads the ones left the same way (`unapply/template.rs`). An apply that adds a template and a draft still pin every template to the request's commit (`Recording::Added`).

## Entry points
`Planner::target` (CLI) and `Update::planned` (API) show `plan.history().templates`, never a pin they built: the plan is the one place that chooses.

## Tests
`update/tests/pin_support.rs` (`Pinned`: three commits, `a` released at 1.0 and 2.0, `b` and `c` never), `pins.rs` (the moves, downgrades, reading), `pin_refusals.rs` (refusals, a template taken out).
