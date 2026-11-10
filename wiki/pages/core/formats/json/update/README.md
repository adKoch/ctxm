---
covers: [crates/core/src/json/update/**, crates/core/src/json/edits.rs, tests/vectors/json/update-*]
reviewed: 2026-11-10
---
# JSON update (3-way merge)

The JSON handler's `merge` (`json/update/`, TSK-106) merges an update per key and per array entry, editing the file
in place so its key order, indentation and line endings stay (ADR-020 §4–5).

| Item | What it covers |
|---|---|
| `conflicts.md` | How a conflicting key is marked, when the whole file merges by lines instead, and why it then stays a conflict |

## Per key and per entry
- Objects on both sides merge key by key, arrays entry by entry, unless the base had another kind of value there.
  Keys go in the new render's order, then those only the base had; the file's own keys are never visited.
- Any other value: changed on one side only takes that side (a key the new render dropped is removed, one it added
  goes after the object's last entry as on apply); the same change on both is no change; different changes (a
  removal counts) are a conflict (ADR-004, `conflicts.md`). Values compare as JSON (`1` = `1.0`, key order and
  layout do not count), so a template that only reformats changes nothing.
- An array entry has no identity but its value: an entry the base had and the new render dropped leaves the file,
  one the new render added that the file lacks is appended once, the file's own entries stay. A template entry whose
  value changed (a hook's command) is therefore removed and its new value appended at the end.
- An entry both sides replaced, each with something else, is a conflict at the array's member (ADR-020 amendment 1,
  TSK-125); the same replacement on both sides is kept once. `entries.rs` finds a replacement by place: a diff of
  the base and each side (longest common subsequence of equal values) gives the base entries a side took out where
  it put entries new to the base. An entry removed on one side, or moved, or taken out with an addition elsewhere is
  no replacement, so one-sided changes and additions on both sides stay clean.
- "Differently" means neither side's new entries (compared by value) are all among the other's (TSK-129). So the same
  replacement where one side also put more new entries there (base `["a","b"]`, ours `["a","X"]`, theirs
  `["a","X","Y"]`) is the union `["a","X","Y"]`. Sides that share only some new entries (`[A,C]` and `[B,C]`, or
  `[X,Y]` and `[X,Z]`) stay a conflict: with no identity, which entry replaced which is unknown.
- A removed entry goes with its comma; in a container whose entries sit on their own lines its whole lines go.
  Removals go in the file's order, so a file that reordered its keys still merges per key. A container that loses
  every entry is written anew with only the added ones (`[]` when none).
- New text and changed values are written as on apply (`../layout.md`): the file's indentation step, colon spacing
  and line ending, the new render's text for a value it wrote on one line.

## Edit plan
`edits.rs` holds the plan the combine and the update share: edits against the untouched text, applied in one pass
by offset. `applied` returns `None` when an edit starts inside an earlier one, so text one edit took out is never
written back (`../../pitfalls/handler-pitfalls.md`); the update then falls back to lines.

Vectors: `tests/vectors/json/update-*`, operation `three-way-merge-json` (ADR-020 §7). Unit tests:
`json/tests/update.rs`, `json/tests/update_conflict.rs`, `json/tests/update_entries.rs`.
