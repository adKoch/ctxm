---
covers: [crates/core/src/toml/**, tests/vectors/toml/**]
reviewed: 2026-11-10
---
# TOML random-triple probe

Random base, ours and theirs through the TOML update, compared with a value-based reference 3-way; it found the
clean line merge of an unmarkable conflict (TSK-119). The source is `agents/worker/probes/toml-random-triple/`
(`Cargo.toml`, `src/main.rs`; args: seed, count; `VECTOR=<dir>` instead prints `merge_lines` and the handler's result
for that case folder's `base`, `ours`, `theirs`): copy it to `agents/<role>/tmp-task/probe/` with a copy of
`Cargo.lock` (recipe: `../../development/working-in-worktrees.md`). The JSON one is `json-triple-probes.md`.

## The probe
- Documents of keys from a set of 6 with scalars, arrays, arrays of tables and tables up to 2 levels; each table is
  written inline, as dotted keys or as `[header]` sections at random per side, 1 in 5 triples in CRLF. 1 to 3 edits per
  side: add, delete, change, extend an array or array of tables, reorder.
- Reference: `toml` 0.8 (in `Cargo.lock`, offline) values, tables merged per key, anything else compared whole.
  `silent_clean` is a clean result where the reference sees a conflict, `wrong_clean` a clean result with another
  value; `*_via_lines` counts those equal to `merge::merge_lines` (the line fallback). 50,000 triples take about 20 s
  in release.
- Noise: the handler compares a value as written, so an inline table against a `[header]` one is a change where the
  reference sees none; read the printed cases before counting one as data loss.

## Findings (TSK-119)
- Before the fix: per 50,000 triples, 174 `silent_clean` and 64 `wrong_clean` via the line fallback (a conflict on a
  table or array of tables merged clean by lines). After it: 0 in 200,000; vector
  `update-unmarkable-conflict-is-a-whole-file-conflict` in `tests/vectors/toml/`.
- Was open after TSK-119, on the per-key path: about 1 in 200 triples ended clean although a table changed on both
  sides, when only its sub-tables differ (base `[b]` with `deps`, ours without `[b]`, theirs adds `[b.c]`:
  clean, `[b.c]` lost).
  Fixed by TSK-120.
- After TSK-119, seed 3, 50,000 triples: `silent_clean=254 wrong_clean=141`, all per-key; `*_via_lines=0`. The cases
  read (#138, #307) are the sub-table class above: one side rewrites a table's layout (inline against `[header]`),
  the other adds a sub-table, which is lost. Fixed by TSK-120.
- After TSK-120 (a table compared with its sub-tables): seed 3, 50,000 triples, `silent_clean=0 wrong_clean=7`;
  seeds 7 and 11, 100,000 each, `silent_clean=0`, `wrong_clean` 16 and 12. Every `wrong_clean` read is one shape: the
  file writes a table as dotted keys, the new render empties it (`[b]` alone), and the table vanishes (reference
  `b = {}`, result no `b`); no conflict hidden. Fixed by TSK-122.
- After TSK-122 (an emptied table written as `[header]`): seed 3, 50,000 triples, and seeds 7 and 11, 100,000 each:
  `silent_clean=0 wrong_clean=0`, `*_via_lines=0`.
- The probe prints only the first 3 `WRONG CLEAN` cases; raise the `wrong < 4` limit in a copy to read them all.
- Hand-made triples (reviewer, TSK-122): in `agents/<role>/tmp-task/cases/<name>/` write `base`, `ours`, `theirs` with
  `printf`, run the copied probe with `VECTOR=../cases/<name>` (first build about a minute, then seconds per case).
  Shapes worth trying for a table change: a dotted table inside a `[section]` followed by another section, a conflict
  inside the emptied table, a CRLF file, an implicit parent table (`[c.d]` only).
- Case #307 also shows a decor loss: taking the other side's item wrote `env= {` and `[model ]`, whitespace of a key or
  header lost (ADR-006): proposed correction `toml-taken-item-loses-whitespace.md`.
