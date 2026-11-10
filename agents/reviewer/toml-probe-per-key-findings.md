# TOML random-triple probe: what the per-key path still shows (TSK-119 review, 2026-11-10)

- Probe: worker's `agents/worker/probes/toml-random-triple/` (on the TSK-119 branch), copied to
  `agents/reviewer/tmp-task/probe/` with `Cargo.lock`; seed 3, 50,000 triples, release build: about 1 min incl. build.
- After TSK-119: `silent_via_lines=0 wrong_via_lines=0`; `silent_clean=254 wrong_clean=141` remain, all per-key.
- The cases looked at (#138, #307) are the sub-table class (`proposed/toml-table-compare-skips-sub-tables.md`): one
  side only rewrites a table's layout (inline vs `[header]`), the other adds/changes a sub-table; the sub-table is lost.
- Case #307 also wrote `env= {` and `[model ]` (a key's or header's whitespace decor lost when the other side's
  item is taken): cosmetic, against ADR-006 formatting preservation; not yet filed.
