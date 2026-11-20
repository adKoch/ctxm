---
covers: [crates/core/src/resolve/**, crates/cli/src/commands/resolve.rs]
reviewed: 2026-10-13
---
# Resolve

Built in TSK-039 (ADR-004, ADR-014). An update records a file it could not merge as `conflicted` in the lock
(`plans/update/README.md`); `status` shows it (`status-and-diff/README.md`); `ctxm resolve <file>` clears it once the user
fixed it. The markers' shape: `../formats/line-merge/conflict-markers.md`.

## Core (`crates/core/src/resolve/`, pure)
- `plan_resolve(files, path)` is the only way a `conflicted` flag is cleared (ADR-004: never resolved silently).
  `path` must be exactly as the lock lists it (`./a.md` is not `a.md`).
- Refusals, in order (`ResolveError`): no lock (`NotManaged`; the CLI prints status's "not managed" message, naming
  the folder), not listed, not conflicted, the file unreadable (symlink or folder, never read through), a marker
  left. A missing file has no markers and can be resolved (an update's modify/delete conflict).
- Markers (`find_marker`): a line exactly `<<<<<<< ours`, or a line **ending** with `||||||| original` or
  `>>>>>>> theirs`, ignoring a `\r\n` ending (CRLF markers since TSK-048, LF ones from earlier versions in a CRLF
  file) and a leading BOM; works on bytes that are not UTF-8. Since TSK-041
  every marker ctxm writes is a whole line, but files marked before have `b||||||| original` and `d>>>>>>> theirs`
  (raw `diffy` output for a side without a final newline), and a user may type before a marker: the lenient match
  keeps seeing them.
  `=======` is not a marker on purpose: a whole line of it is also a Markdown setext heading underline, and every
  conflict has the two trailing markers. The error names the first marker and its line (from 1).
- The plan is the lock alone, re-rendered with the flag cleared by the history's `compose_update` with empty
  `UpdatedFiles`: no managed file or stored copy is written, so the file then shows as `modified` (or `unchanged`
  if the user kept the new render). `conflicts_left()` gives the exit code.

## With content (TSK-046, the local server's editor)
- `plan_resolve_with_content(files, path, content)`: the same refusals in the same order, the file on disk still
  read first (a symlink is `Unreadable` even with content), the markers looked for in `content` instead.
- `change()` uses the apply's `ChangeKind`: `Modify` (content differs from the disk) writes the file with its own
  flag; `Create` (file missing) writes it with the lock's `ManagedFile::executable`; `Unchanged` (same bytes, or
  `plan_resolve`) writes only the lock. The file and the lock are one `WritePlan`, so `write_all` is all or nothing;
  the rendered copy is untouched. `before()` and `content()` give the two sides of the review's diff (`None` before
  is `/dev/null`; diff them with `status::ChangeSides` as `ctxm apply`'s review does).
- `risks()` is `apply::risks_of(path, content, flag after)` whenever content is given, `Unchanged` included, as an
  apply marks every planned file; empty for `plan_resolve`. `code_running_changes()` is 1 only for a written file
  (`Create`, `Modify`) with a mark.
- `id()`: hex SHA-256 (`apply::identity::Fingerprint`, tag `ctxm resolve plan 1`) over the path, the lock before
  (rendered), the file on disk (bytes and flag), the content and the write plan. Without content the plan has an id
  too; the CLI ignores it.

## CLI (`commands/resolve.rs`)
- Writes the plan through `ProjectDir` (`project-fs`), then prints `resolved <path>` and, while others are left,
  how many; porcelain prints one `resolved <path> <left>` record. Exit 2 while conflicts are left, else 0; every
  refusal is exit 1 with nothing written.

Tests: `crates/core/src/resolve/tests.rs` (content: `tests/with_content.rs`, `tests/content_review.rs`); e2e
`tests/e2e/tests/cli_resolve.rs`, whose conflicted history comes from
`ctxm_e2e::managed_project::write_conflicted_project` (no `update` needed).
