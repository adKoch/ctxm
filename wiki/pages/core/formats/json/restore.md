---
covers: [crates/core/src/unapply/restore.rs, crates/core/src/json/update/**, tests/vectors/json/unapply-*]
reviewed: 2026-11-10
---
# JSON restore (unapply)

An unapply takes a template's keys and array entries out of a `.json` file with the update's per-key merge
(`update/`), keeping the project's own keys, entries and edits (TSK-107, ADR-020 §6, ADR-016).

## How it runs
The restore (`unapply/restore.rs`) passes a `.json` file to `merge_file`, which calls `JsonHandler::merge` with base
the stored render, ours the file on disk and theirs the stored original
(`../../history/plans/unapply-plan/restore.md`). No JSON-only code was needed: the update's rules give the restore.

| What the template did | What the unapply does |
|---|---|
| Added a key (a server in `mcpServers`, a whole `permissions` object) | Removes it with its line; the user's keys around it stay |
| Added array entries | Removes them; the user's entries stay, in their places; an array left with none is `[]` |
| Overrode a value (`json-override`) | Writes the original value back, in the file's layout |
| Took keys out (`replace`) | Appends them again after the file's last key |

The user's edits stay where they touch only their own keys: a reordered file keeps its order, a changed value of a
key the template left alone keeps the change. An entry the user also had before the apply stays (the original has
it).

## Clashes
A key the template's part set and the user then edited, or deleted while the template had overridden it, is a
conflict at that key, as on update. The unapply never writes the marked text: the file stays as it is and the
original is held (`Keep(Conflict)`), so nothing is lost. A conflict the per-key merge cannot mark makes the whole
file a conflict even where the line merge alone would come out clean (`update/conflicts.md`, TSK-115; unit test
`a_conflict_the_merge_cannot_mark_keeps_the_file_and_holds_the_original`, vector
`unapply-unmarkable-conflict-keeps-the-file`). An edit inside a key the template added (an argument of its
server) is such a conflict too. An array entry the user edited is a new entry to the merge, so it stays and the
template's old one goes. Only where the original held, in that entry's place, an entry the render lacks (a
`replace` took it out) is it an entry replaced on both sides, a conflict since TSK-125 (`update/README.md`).

## After a resolved conflict
`ctxm resolve` stores nothing but the cleared flag (`../../history/resolve.md`), and the `rendered` copy is the
update's new render, so the unapply cannot tell a resolution from an ordinary edit (settled in TSK-124, option C).
A key resolved with the template's value equals the render and comes out as the template's; a key resolved with
the project's value inside a key the template added is an edit there, so the file is kept with the original held,
and `ctxm unapply --take-original <file>` gives the original back. Vectors `unapply-resolved-conflict-*` (the
owner's v0.5.0 smoke test); e2e `cli_json_resolved_journey.rs`, `unapply_*_resolved_*`.

## Known limits
- An original with only whitespace (an empty file the apply filled) is not a JSON value, so the whole file merges by
  lines: an unedited file comes back empty, an edited one is a conflict.
- Entries have no identity but their value: an entry the user added that equals one of the template's is taken out
  with it.

Vectors: `tests/vectors/json/unapply-*`, operation `restore-json` (the handler's merge, sides as above). Unit tests:
`unapply/tests/json.rs` (the acceptance scenarios through `plan_unapply`).
