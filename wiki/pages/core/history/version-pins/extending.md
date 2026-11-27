---
covers: [crates/core/src/update/whole/recording.rs, crates/core/src/history/tests/pin_support.rs, tests/e2e/src/lock_pins.rs]
reviewed: 2026-11-27
---
# Version pins: who records them, and extending them

Which plan records which pin today, and how to record, read or add a pin without breaking what a project recorded (`README.md`).

## Who records which pin
One place decides: `Recording::pins_after` (`crates/core/src/update/whole/recording.rs`). An update, an added template and a draft record every template as a commit pin at the request's commit (`pinned_to_request`); a template taken out leaves the others' pins as recorded (`kept_pins`). A first apply records a commit pin (`apply/plan/records.rs`). So an update of a version-pinned template still writes a commit pin at the library's current commit; moving templates to versions is not built yet. The entry points build commit pins too: `TemplatePin::Commit(library.commit())` in the CLI's apply and update `Planner`s and the API's incoming.

## Reading order
`history/pin.rs` (the type, `is_commit_id`, `PinProblem`), `history/pin/released.rs` (`check_version_pins`), `history/lock/convert.rs` (`pin_of`), `history/validate.rs` (`check_pin`), then `Recording::pins_after`.

## Adding the next case
- **Recording a version:** build `TemplatePin::Version` from the `Release` that was read (`version`, `commit`: the full id the release names), and choose it in `pins_after` or in the request, never in an adapter, so the CLI and the API cannot disagree.
- **Reading a template at a recorded version:** call `check_version_pins` first, then open the recorded commit, never the tag (`../../library/storage-and-pins.md`).
- **A new pin form:** a variant of `TemplatePin` and its `commit()`; its lock key in `LockTemplate` with a row in `lock/versions.rs`'s `added_keys` and a new format version; its check in `check_pin`; a round trip test and a refusal test naming the template.

## What must not change
- `pin.commit()` is the commit read, for every pin.
- Formats 1 to 7 read as commit pins; a lock is written only in the newest format.
- A pin is checked on save and on read alike (`render_lock` runs `History::validate`).
- A release that names another commit, or none, is refused; it is never followed or read as unreleased work.

## Tests and their support
Core: `crates/core/src/history/tests/version_pins.rs` (the lock form and its refusals), `pin_releases.rs` (`check_version_pins` against `MemoryLibrary`), `unapply/tests/taking_out/pins.rs` (the templates left keep their pins; a moved release is refused). Through the binary: `tests/e2e/tests/cli_lock_pins.rs` (a project ctxm 0.7 locked) and `cli_lock_pin_refusals.rs` (each hostile pin refused by every reader, nothing written).
- `history/tests/pin_support.rs`: `version_pin(version, commit)`, and `repinned(project, template, pin)`, a `MemoryProject` whose lock records the pin.
- `tests/e2e/src/lock_pins.rs`: `pinned_to_version(lock, template, version)`, a lock text pinned in format 8, the version unchecked so refusals can use it; `legacy_sandbox::locked_by_0_7` is the project 0.7 left.
