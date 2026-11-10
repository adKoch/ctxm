# JSON random-triple probe with a mixed indent per side (TSK-115 review, 2026-11-10)

- Source: `agents/reviewer/json-random-triple-probe/` (Cargo.toml + main.rs; put main.rs in `src/`, path to
  ctxm-core per the probe crate recipe). Args: seed, count. 50,000 triples take about 20 s in release.
- Each side gets its own indent (2 spaces, 4 spaces, tab) and nested values are written inline 1 time in 3, so many
  triples fall back to the line merge. Keys from a set of 6, so deletes, re-adds and reorders collide often.
- Before TSK-115 it found about 2 silent clean results per 50,000 (vs 1 in 51,000 with one style per triple): a
  key ours deleted and theirs changed (`Decision::Conflict` with no member in the file) merged clean by lines.
  After TSK-115: 0 in 200,000.
- Pitfall: a "whole file conflict" shape check also matches diffy's own output when every line differs (different
  indents), so ~3.6% of triples have that shape before and after the fix; compare with `merge::merge_lines` instead.
- `fallback_ours_differs` (ours section of a conflicted line merge != the file) is not data loss: clean changes land
  outside the hunks (json-probes.md).
