# History lock and ProjectFiles port: probes (TSK-013 review, round 1)

- A probe crate calling `parse_lock` with ~30 hand-written locks covers the hostile-lock matrix in one run (under a
  minute in release). Shapes worth keeping: `.CTXM/…`, `.ctxm` bare, `a/.ctxm/x` (accepted: only the top folder is
  history), `CLAUDE.md` + `claude.md` (accepted: duplicates are compared case-sensitively), `a` + `a/b` (accepted by
  the lock, refused later by `WritePlan`), `.ctxm::$INDEX_ALLOCATION/x` (accepted: `check_relative` allows `:`; on
  NTFS it names the `.ctxm` folder), a quoted key `"\u001b[2J"` (serde's "unknown field" message echoes it raw).
- `#[serde(deny_unknown_fields)]` plus a version check after deserializing means a newer-format lock that adds a key
  is reported as "invalid: unknown field", never as "newer version": read `version` first with a lenient struct.
- Byte-exact round trip: `render(parse(render(h))) == render(h)` held for values with newlines, quotes and
  backslashes (the toml crate picks `'''` / `"""` forms); an empty history renders `templates = []` / `files = []`
  before `[values]`.
- A 19 MB lock (200 000 files) parses and validates in ~1.1 s release: size is not a practical attack today.
- Port contract questions to ask of any write port: in-project symlinks (a managed path through a symlink into
  `.ctxm/`, or `.ctxm/` or `.ctxm/rendered` itself a symlink to elsewhere in the project) are not "escapes" but still
  redirect writes; what the error says when the rollback itself fails; whether a missing stored copy can be told
  apart from an absent one.

## Round 2
- Collision checks written as "for each path, scan all paths" (`starts_with(key + "/")`) are quadratic: a 100 000-file
  lock (10 MB) took 30 s against 1 s before. Time the probe at two sizes (20k and 100k) whenever a check is added
  over all files; a sorted set with `range(key + "/"..)` keeps it O(n log n).
- `to_lowercase()` is not what a file system folds: `aσ`/`aς` (NTFS upper-cases both to Σ) and NFC `é` versus NFD
  `é` (one file on APFS) pass. The adapter, which sees the real file system, is the place to catch the rest.
- "Passes through a symlink" leaves open the last component: say whether a managed file that is itself a link
  (`CLAUDE.md -> AGENTS.md`, common) is refused, followed or replaced by the rename.

## Round 3
- After the sorted-set fix: lock 20k/100k/200k files in 0.19/1.0/2.1 s (release; the version pre-read parses the
  text twice), `WritePlan::new` 20k/100k/200k in 0.01/0.09/0.21 s. Probe the sibling that sorts between `k` and `k/`
  (`k-x`, since `-` < `/`): the `range(k + "/"..)` lookup still finds `k/x`.
