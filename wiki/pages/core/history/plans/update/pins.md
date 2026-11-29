---
covers: [crates/core/src/update/scope.rs, crates/core/src/update/targets.rs, crates/core/src/update/pinned.rs, crates/core/src/update/tests/pin_support.rs, crates/core/src/update/tests/pins.rs, crates/core/src/update/tests/pin_refusals.rs, crates/core/src/update/tests/released_pins.rs, crates/core/src/update/tests/pin_layers.rs]
reviewed: 2026-11-29
---
# Updating with pins

Which templates an update moves, to which pin, how each is read and how a move to an older version is marked (behaviours
`update-one-template`, `pin-template-to-commit`; `whole.md`).

- **Rule (REQ-010 §2.6, A1.3 j):** `update` moves every template to its latest version; `update <template>` only that
  one; with a version named, to that version.
- **Rule (REQ-010 A1.3, h):** an older version may be named; the plan marks the template's line as a downgrade, and the
  normal question stays the only confirmation.
- **Rule (REQ-010 A1.4, D7/Q1 c):** a template can move to a commit pin and from one; a template never released is
  pinned to the commit the library is opened at, which is what a 0.7 commit lock's first update does.
- **Rule (REQ-010 §3; 4A's abuse case):** every version pin the lock records, of a template that moves or stays, is
  checked against its release before anything is chosen; a moved or deleted tag refuses the update, naming both commits,
  and nothing is written.

## The request
`plan_update(library, project, &request)` is `plan_scoped_update` with `UpdateScope::Every`.
`ScopedUpdate { request, scope }` names the scope: `Every`, or `Only(UpdateTo)` for `request.template`, with
`UpdateTo::Latest`, `Version(v)` or `Commit(id)`. `request.commit` is the commit the library store is opened at.

## The pins chosen (`targets.rs`)
`choose` runs `check_version_pins` over every template of the lock (`UpdateError::Pin`: `Moved` or `Gone`,
`../../version-pins/README.md`), then gives `Chosen { pins, downgrades }` before any file is planned;
`Recording::Update(Chosen)` records them (`Recording::pins_after`).
- `Latest`: the first of `Releases::of_template`, as `Version { version, commit }` with the commit the release names;
  none, `Commit(request.commit)`.
- `Version(v)`: that release; none is `UnknownVersion`.
- `Commit(text)`: `apply::commit_pin` resolves it and the pin records its full id; a branch, a tag or a revision, a
  commit the library lacks, or an abbreviation that fits several commits is
  `UpdateError::Plan(ApplyError::Library(LibraryError::CommitPin))` (`../../../library/versions/port/commit-pins.md`);
  a store that cannot answer is `Plan` too, with a `StoreError`.
- A template not moved keeps its pin.
- A `Downgrade { template, from, to }` is a move between two versions to one later in the order (`latest_first`); a move
  from or to a commit pin names none. `UpdatePlan::downgrades()` lists them; `Downgrade::name()` is the mark word
  `downgrade` (`words.rs`).

`ctxm update` (`Every`) also moves a never-released template the owner pinned to an older commit on purpose to the
library's commit: `update` means every template to its latest (§2.6). A pin the owner wants kept is kept by updating the
other templates by name (`update <template>`). Main's ruling on 4C's inspection (`ctxm/main/decisions-0.8.md`); the
owner judges it at RC acceptance.

## Reading each template (`pinned.rs`)
`listed_at` turns the pins after into `Listed` templates for `flatten_listed_with_own` and `Writers`: a version pin
reads its release (`ReadFrom::at_version`), even when the release is the commit the library is opened at, so it is the
same layer a link to that version reads (`../../../library/versions/two-versions/README.md`); a commit pin spelled as
the opened commit (any case) reads `Now`, any other `ReadFrom::Commit` by the full id `full_commit_id` resolves, refused
as `LibraryError::CommitPin` naming that template. A template taken out reads the ones left the same way
(`unapply/template.rs`).

## Entry points
The CLI's `update` and the API's `Update::planned` show `plan.history().templates`, never a pin they built: the plan is
the one place that chooses.

## Tests
`update/tests/pin_support.rs` (`Pinned`: three commits, `a` released at 1.0 and 2.0, `b` and `c` never), `pins.rs` (the
moves, downgrades, reading), `pin_refusals.rs` (refusals, a template taken out), `released_pins.rs` (a moved or deleted
release through every scope), `pin_layers.rs` (a version pin is a link's layer); through the binary
`tests/e2e/tests/cli_lock_pin_refusals.rs`.
