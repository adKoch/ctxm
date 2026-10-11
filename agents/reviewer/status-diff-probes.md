# Probing `ctxm status` / `ctxm diff` (TSK-030 review)

- No `apply` yet: a managed project is built by hand in seconds: `.ctxm/ctxm.lock` (`version = 1`, `[values]`,
  `[[templates]]` name/source/commit, `[[files]]` path/template/merge_type/executable/base=false) plus
  `.ctxm/rendered/<path>` copies. Then edit, delete, `chmod 000`, or symlink files and run with `-C`.
- `chmod 000` on any file read through `ProjectDir::read` prints "could not write ..., nothing was changed" (the
  adapter maps every I/O error to `ProjectError::Failed`); filed as proposed `project-read-error-says-write.md`.
- Content escaping in diff uses `escaped_keeping_lines`: tab -> `\u{9}`, CR -> `\u{d}`, ESC -> `\u{1b}`.
