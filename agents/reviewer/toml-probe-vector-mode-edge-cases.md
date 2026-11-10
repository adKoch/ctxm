# TOML probe VECTOR mode for review edge cases (TSK-122 review, 2026-11-10)
- To check a TOML handler fix on several hand-made triples without touching the worktree: copy the probe crate
  (wiki testing/probes/toml-triple-probes.md) to `agents/reviewer/tmp-task/probe/`, write case folders
  (`base`, `ours`, `theirs` via `printf`) in `agents/reviewer/tmp-task/cases/<name>/`, run with `VECTOR=../cases/<name>`.
  Each run prints `merge_lines` then the handler result; first build about a minute, then seconds per case.
- Shapes worth trying for a TOML table change: dotted table inside a `[section]` followed by another section, a
  conflict inside the emptied table, a CRLF file, an implicit parent table (`[c.d]` only).
