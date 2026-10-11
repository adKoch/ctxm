---
covers: [crates/core/src/history/**]
reviewed: 2026-10-11
---
# Probing the history lock and a write port

- A probe crate calling `parse_lock` with about 30 hand-written locks covers the hostile-lock matrix in one run
  (under a minute in release). Shapes: `.CTXM/...`, `.ctxm` bare, `a/.ctxm/x` (accepted: only the top folder is
  history), `CLAUDE.md` + `claude.md` (accepted: duplicates compare case-sensitively), `a` + `a/b` (accepted by the
  lock, refused later by `WritePlan`), `.ctxm::$INDEX_ALLOCATION/x` (accepted: `:` is allowed; on NTFS it names the
  `.ctxm` folder), a quoted key `"\u001b[2J"` (a serde message may echo it raw).
- Byte-exact round trip: `render(parse(render(h))) == render(h)` for values with newlines, quotes and backslashes.
- **Time every check over all files** at two sizes (20k and 100k files). "For each path, scan all paths"
  (`starts_with(key + "/")`) took 30 s at 100k against 1 s; a sorted set with `range(key + "/"..)` is O(n log n).
  Also probe the sibling that sorts between `k` and `k/` (`k-x`, since `-` < `/`). Now: lock 20k/100k/200k files in
  0.19/1.0/2.1 s, `WritePlan::new` in 0.01/0.09/0.21 s (release).
- `to_lowercase()` is not what a file system folds: `aσ`/`aς` (NTFS upper-cases both to Σ) and NFC against NFD `é`
  (one file on APFS) pass the core. The adapter, which sees the real file system, must catch the rest.
- Questions for any write port: a managed path through an in-project symlink (`.ctxm/` or `.ctxm/rendered` itself a
  link) is no escape but still redirects writes; a managed file that is itself a link (`CLAUDE.md -> AGENTS.md`):
  refused, followed or replaced?; what the error says when the rollback itself fails; whether a missing stored copy
  can be told from an absent one. Answers: `../../core/history/project-files.md`.
