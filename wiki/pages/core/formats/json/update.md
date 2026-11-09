---
covers: [crates/core/src/json/update/**, crates/core/src/json/edits.rs, tests/vectors/json/update-*]
reviewed: 2026-11-09
---
# JSON update (3-way merge)

The JSON handler's `merge` (`json/update/`, TSK-106) merges an update per key and per array entry, editing the file
in place so its key order, indentation and line endings stay (ADR-020 §4–5).

## Per key and per entry
- Objects on both sides merge key by key, arrays entry by entry, unless the base had another kind of value there.
  Keys go in the new render's order, then those only the base had; the file's own keys are never visited.
- Any other value: changed on one side only takes that side (a key the new render dropped is removed, one it added
  goes after the object's last entry as on apply); the same change on both is no change; different changes (a
  removal counts) are a conflict (ADR-004). Values compare as JSON (`1` = `1.0`, key order and layout do not count),
  so a template that only reformats changes nothing.
- An array entry has no identity but its value, so arrays never conflict: an entry the base had and the new render
  dropped leaves the file, one the new render added that the file lacks is appended once, the file's own entries
  stay. A template entry whose value changed (a hook's command) is therefore removed and its new value appended at
  the end.
- A removed entry goes with its comma; in a container whose entries sit on their own lines its whole lines go.
  Removals go in the file's order, so a file that reordered its keys still merges per key. A container that loses
  every entry is written anew with only the added ones (`[]` when none).
- New text and changed values are written as on apply (`layout.md`): the file's indentation step, colon spacing and
  line ending, the new render's text for a value it wrote on one line.

## Conflicts
The lines of the file's member (from its key's line start to its value's line break, comma included) give way to
the markers of `../line-merge/conflict-markers.md`: ours is those lines byte for byte; original and theirs are the
member as that side wrote it (key to end of value), at the file's indentation, with the file's comma, every break
in the file's line ending. A side without the key has an empty section. Markers end in the file's line ending.
Keeping any one section and deleting the markers leaves valid JSON: when the member is its object's last (no comma
of its own) and a side lacks the key, the block also takes in the member before it, and a section without the key
keeps that member without its comma (TSK-106 review). Unit test: `keeping_any_one_section_leaves_valid_json`.

## Line-based fallback
The whole file merges line by line (`merge::merge_lines`, `../line-merge/README.md`) instead when a side is not one
JSON value or holds only whitespace, the roots differ in kind, a conflicting member shares a line with another
entry (an object on one line), the file removed a key the new render changed (no lines of the file show it), or two
edits overlap (a conflict on the last entry of an object that also gets a new key). An update is never refused.

## Edit plan
`edits.rs` holds the plan the combine and the update share: edits against the untouched text, applied in one pass
by offset. `applied` returns `None` when an edit starts inside an earlier one, so text one edit took out is never
written back (`../handler-pitfalls.md`); the update then falls back to lines.

Vectors: `tests/vectors/json/update-*`, operation `three-way-merge-json` (ADR-020 §7). Unit tests:
`json/tests/update.rs`, `json/tests/update_conflict.rs`.
