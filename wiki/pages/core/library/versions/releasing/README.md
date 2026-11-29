---
covers: [crates/core/src/library/release_plan.rs, crates/core/src/library/release_plan/**, crates/core/src/library/releases/template_name.rs]
reviewed: 2026-11-27
---
# Planning a release

How the core plans the release of a template at a version the owner names: the refusals, the released `template.toml`,
the review and the plan's identifier (REQ-010 §2.2, §2.3, A1.1, A1.5; behaviour `release-template`).

- **Rule (REQ-010 A1.1):** the owner names the version; a version that exists is refused.
- **Rule (REQ-010 §2.2):** releasing shows what changed since the last version first.
- **Rule (REQ-010 §2.3, l):** a link without a version is written as the latest version when the linking template is
  released, and stays on it.
- **Rule (REQ-010 §3, A1.5):** a release with no change is refused (the CLI exits 1).
- **Rule (D6/Q2):** a link without a version to a template never released is refused, naming it.

| Item | What it covers |
|---|---|
| `refusals.md` | The checks in their order, each refusal, and the name only the store can refuse |
| `extending.md` | The reading order, adding a refusal or a reviewed kind of file, tests, what must not change |

## The plan
`plan_release(library, &ReleaseRequest { template, version, read_at })` takes the texts as given and the library's
identifier the entry point read the library at. It writes nothing. A `ReleasePlan` holds:
- `release()`: the `NewRelease` that `ReleaseWriter::store_release` is given (`../port/writes.md`), its template a
  `TemplateName`;
- `since()`: the latest version before it, `None` for a first release;
- `review()`: the template's files that differ, each a `ReviewedFile` (`file`, `before`, `after`, `marks`, `change()`,
  `risks()`); for a first release every file. `marks` (`marks.rs`) are the `CodeMark`s (target, `CodeRisk` from apply's
  `risks_of`) of a created or modified file wherever an entry lands it; `template.toml`'s are those of every entry it
  adds or changes, so a retargeted unchanged fragment is marked. `code_running_changes()` counts the marked files. A
  file is `TemplateFile::Manifest` (`template.toml`) or a fragment file the template's entries name, a directory
  fragment's files one by one. A linked template's files are not its files.
- `id()`: hex SHA-256 over the template, the version, the released text, `read_at`, `since` with its commit and its
  release time, and every reviewed file (tag `ctxm release plan 2`).

The checks it runs and their refusals, in order: `refusals.md`.

## The released text
Only the value of each `link` that names no version changes, written as a TOML string `<name>@<latest>`, in an
`[[entry]]` table or in an inline table of an `entry = [...]` array; every other byte stays, comments included. The
edited text is read back: one that does not read as the same template with only those links changed is refused
(`LinksUnwritable`). After a release the library's `template.toml` holds the released text (`../port/writes.md`), so a
later release of the linked template moves nothing.

## Bound to the library's state
A plan made again after the library moved on (a commit, a new latest version of a linked template, or the latest version
tagged again at another time) has another identifier, and the store refuses an old plan's `read_at` as `Stale`. A
version tagged by hand between plan and write is refused as `AlreadyReleased` and never moved. A tag made by hand does
not move the library's identifier (the owner accepted this limit, Q-O11), so between the plan and the write a link can
stay on the version that was the latest when planned.

Tests: `crates/core/src/library/tests/release_planning.rs`, `release_plan_refusals.rs`, `release_plan_link_refusals.rs`,
`release_plan_writes.rs`, on `release_support.rs`.
