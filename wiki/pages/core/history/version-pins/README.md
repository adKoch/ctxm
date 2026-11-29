---
covers: [crates/core/src/history/pin.rs, crates/core/src/history/pin/**, crates/core/src/history/lock/**]
reviewed: 2026-11-29
---
# Version pins

What a project records of the library each template is read from: a released version with the commit its release named,
or a library commit (`TemplatePin`, `crates/core/src/history/pin.rs`).

- **Rule (REQ-010 §2.6):** a project records each template's version instead of one library commit.
- **Rule (REQ-010 A1.4):** a template may be pinned to a library commit instead of a version; such a pin is a commit,
  never a version.
- **Rule (REQ-010 §3):** a released version never changes: its tag never moves.
- **Rule (REQ-010 §2.8, A1.4):** a project pinned to one commit by ctxm 0.7 keeps working until its next update.

## The pin
`AppliedTemplate { name, source, pin }`. `TemplatePin::Version { version, commit }` holds the commit the release named
when the project recorded it; `TemplatePin::Commit(commit)` the commit itself. `pin.commit()` is the commit the template
is read at, for either; `pin.version()` is `None` for a commit pin. Every reader of the old `commit` field reads
`pin.commit()`: the API's status reply and the porcelain `applied` record keep their fields, the commit being the
resolved one.

## In the lock (format 8)
A `[[templates]]` table with `version` is a version pin; without it, a commit pin. `version` comes before `commit`:
```toml
[[templates]]
name = "coding"
source = "local"
version = "2.1-a"
commit = "0123456789abcdef0123456789abcdef01234567"
```
Formats 1 to 7 read as commit pins; a `version` in one of them is
`HistoryError::NeedsVersion { key: "version", version: 8 }` ("needs format version 8"). The next save writes format 8,
which 0.7 cannot read. Keys and the other versions: `../ctxm-folder/lock.md`.

## Checks (`history/validate.rs`, `lock/convert.rs`)
The lock is outside input; a refusal names the template, escaped, and nothing is written.
- `source` and `commit` are printable ASCII without spaces (`InvalidField`, as before).
- `commit` is a commit id, `is_commit_id`: 4 to 40 hex digits, either case, as `open_at` and `open_commit` take one. A
  branch, a tag (a release's own too), `HEAD~1`, 3 digits or 41 are `InvalidPin` with `PinProblem::NotACommitId`, for
  both pins.
- **Rule (4A inspection, main):** beside a `version` the commit is the full id the release named, `is_full_commit_id`:
  40 digits, else `PinProblem::NotAFullCommitId`. A commit pin may keep an abbreviation.
- `version` follows the grammar (`../../library/versions/README.md`): else `InvalidPin` with `PinProblem::Version`.
- A future format is `UnsupportedVersion`, as before.

## Against the releases (`pin/released.rs`)
`check_version_pins(releases, templates)` finds each version pin's release (`Releases::of_template`, `find`): one that
names another commit now is `PinError::Moved` (both commits; advice: put the tag back), none any more `PinError::Gone`.
Commit ids compare in either case. Commit pins are not looked up. It reads only the port's listing and opens nothing. A
moved release is refused against the project's record, as the port lists the commit a tag names now
(`../../library/versions/port/reading.md`); a release that is gone is refused too, as nothing says the recorded commit
is still that version.
- Called by every plan that keeps other templates at their pins, before it plans: `choose` (an update),
  `plan_applying_to` (an added template), the draft's apply, `plan_unapplying` (`UnapplyError::Pin`,
  `../plans/unapply-plan/several.md`), and `project_versions` (`ctxm status`: refused, exit 1, only for a moved or gone
  release; a library it cannot read only leaves the facts out).

| Item | What it covers |
|---|---|
| `extending.md` | Which plan records which pin; recording or reading a version, a new pin form, what must not change; tests and their support |
