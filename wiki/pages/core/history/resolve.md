---
covers: [crates/core/src/resolve/**, crates/cli/src/commands/resolve.rs]
reviewed: 2026-10-12
---
# Resolve

Built in TSK-039 (ADR-004, ADR-014). An update records a file it could not merge as `conflicted` in the lock
(`plans/update-plan.md`); `status` shows it (`status-and-diff.md`); `ctxm resolve <file>` clears it once the user
fixed it. The markers' shape: `../formats/conflict-markers.md`.

## Core (`crates/core/src/resolve/`, pure)
- `plan_resolve(files, path)` is the only way a `conflicted` flag is cleared (ADR-004: never resolved silently).
  `path` must be exactly as the lock lists it (`./a.md` is not `a.md`).
- Refusals, in order (`ResolveError`): no lock (`NotManaged`; the CLI prints status's "not managed" message, naming
  the folder), not listed, not conflicted, the file unreadable (symlink or folder, never read through), a marker
  left. A missing file has no markers and can be resolved (an update's modify/delete conflict).
- Markers (`find_marker`): a line exactly `<<<<<<< ours`, or a line **ending** with `||||||| original` or
  `>>>>>>> theirs`, ignoring a `\r\n` ending and a leading BOM; works on bytes that are not UTF-8. `diffy` 0.4.2
  writes `<<<<<<< ours` at a line start but appends the other markers straight after the previous side's text, so
  a conflict at the end of a file without a final newline gives `b||||||| original`, `c=======`,
  `d>>>>>>> theirs` (`diffy::merge("a\nc", "a\nb", "a\nd")`); whole-line matching would miss them.
  `=======` is not a marker on purpose: a whole line of it is also a Markdown setext heading underline, and every
  conflict has the two trailing markers. The error names the first marker and its line (from 1).
- The plan is the lock alone, re-rendered with the flag cleared by the history's `compose_update` with empty
  `UpdatedFiles`: no managed file or stored copy is written, so the file then shows as `modified` (or `unchanged`
  if the user kept the new render). `conflicts_left()` gives the exit code.

## CLI (`commands/resolve.rs`)
- Writes the plan through `ProjectDir` (`project-fs`), then prints `resolved <path>` and, while others are left,
  how many; porcelain prints one `resolved <path> <left>` record. Exit 2 while conflicts are left, else 0; every
  refusal is exit 1 with nothing written.

Tests: `crates/core/src/resolve/tests.rs`; e2e `tests/e2e/tests/cli_resolve.rs`, whose conflicted history comes from
`ctxm_e2e::managed_project::write_conflicted_project` (no `update` needed).
