# JSON handler probes (TSK-105 review, 2026-11-09)

A probe crate (wiki/pages/development/working-in-worktrees.md) over `JsonHandler::combine`, each case under
json-merge and json-override, ran in about a minute. Shapes worth keeping for TSK-106/107 reviews:
- override of the last member plus an added key (replace and insertion meet at one offset);
- object vs scalar vs array clashes, root of another kind (override replaces the whole file);
- empty `{}`/`[]` nested in a spread file and as the root; one-line file with a spread fragment;
- closing bracket on the last entry's line; first entry on the `{` line; tabs; trailing spaces after the last entry;
- CRLF file with a multi-line override; mixed endings (new lines take the first break);
- BOM-only fragment, BOM + whitespace-only file; duplicate keys via escapes (`"a"`, `"a"`);
- nesting 128 (valid) and 129 (invalid); huge exponents (`1e99999999999999999999` saturates: equal to `...98`);
- bad existing / bad fragment x [None, replace, skip-if-exists, append].
Result in TSK-105: no data loss or panic; only the exponent saturation and lone-surrogate keys as odd corners.

## Update probes (TSK-106 review, 2026-11-09)
A probe over `JsonHandler::merge` with a serde_json reference merge (objects by key, arrays: drop base-only-and-not-
theirs, append theirs-new once) and 20,000 random base/ours/theirs triples (pretty, compact, CRLF, tabs): compare a
clean result's value with the reference; tell the per-key path from the fallback by comparing with
`merge::merge_lines`. serde_json is in Cargo.lock (offline ok). Note: serde_json sorts keys, so key reordering
needs hand-made cases.
- Shapes that found something: a key removed by the template (or added on both) that is the file's last member:
  keeping the empty side leaves a dangling comma on the line before; keys the user reordered and the template
  removed at the end (removal indices come out of order: overlap, whole-file line merge).
- "Keep one side → valid JSON" check: strip markers keeping one side, parse with serde_json.

## Update probes, round 2 (TSK-106 review, 2026-11-09)
Same probe plus a renderer that shuffles ours' key order (exercises out-of-order removals) and a "keep each of the
three sections → serde_json parses" check: 20,000 triples, 1,048 per-key conflicts, every section valid, no invalid
clean result. "Take ours section == the file" is NOT an invariant of a per-key merge (other clean changes land
outside the block), so don't count it as data loss. What still breaks "any section is valid JSON": comma-first
layouts (`"a": 1\n  , "b": 2` with the first member conflicting and an empty side) and a comma on its own line
after the member before a last one (original/theirs sections drop it). Rare layouts; probe them by hand
(`src/bin/edge.rs` in the probe crate).

## Unapply probes (TSK-107 review, 2026-11-09)
Probe crate in the worktree's `agents/reviewer/tmp-task/probe/` (own `[workspace]`, copied lock, serde_json and
fastrand from the lock, offline): random original + fragment, render = `JsonHandler::combine` (json-merge or
json-override), ours = the render parsed by a tiny order-keeping parser, then 1-3 user edits (add key/entry, delete,
change scalar, shuffle an object) and printed in one of 5 styles (2-space, tab, CRLF, compact, BOM). Run
`merge(render, ours, original)` and compare clean results with a serde_json reference 3-way (objects per key,
arrays: drop base-only-not-theirs, append theirs-new). Only clean results matter for unapply (a conflict is
Keep(Conflict), nothing written). 100,000 triples in about 1 min (release build): ~51,000 clean, 1 wrong.
- The wrong one: the per-key path finds conflicts (two adjacent template keys the user edited) but cannot write them
  (`unmarkable` or overlapping edits), falls back to `merge_lines`, and diffy's alignment turns the template's
  deletion into "both deleted" when the user also reordered an earlier object: Clean = ours, template keys kept,
  history released. Hand-made file: `probe/cases/nB nO nT`; `src/bin/edge.rs` (handler) and `src/bin/lines.rs`
  (`merge_lines`) take base ours theirs paths.
- Pure-line form of the diffy ambiguity: base `x ] A P }`, ours `H A1 P1 ] }`, theirs `x ] }` merges clean to ours.
- Out-of-order removals (user swapped two template keys) are now handled per key (TSK-106 round 2): clean.
