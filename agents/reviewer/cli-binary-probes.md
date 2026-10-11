# Probing the `ctxm` binary (TSK-027 review)

- Isolate every run: `env -i HOME=<temp> PATH=... <vars> target/debug/ctxm ...`; never the owner's HOME or XDG dirs.
- A real terminal without a test harness: `script -qec "<command>" /dev/null | cat -v` shows the ANSI codes
  (`^[[31m`); compare with `NO_COLOR=1`, `NO_COLOR=` (empty means colour stays on) and `--porcelain`.
- Output errors: `ctxm templates | head -1` against a library with a few thousand templates (broken pipe) and
  `ctxm ... >/dev/full` (disk full). `println!` panics in both and the process exits 101, outside the fixed codes
  0-3 of ADR-014.
- Hostile names: the git adapter drops template folders whose names hold control characters, and the core refuses
  such fragment, target and variable names with an escaped error, so the CLI's own escaping is reached only by
  variable values and combining marks (`é`). Test the porcelain and the preview with the same value: they can
  disagree (`'` vs `\'`).
- Library location edge cases worth one run each: relative `CTXM_LIBRARY` with `-C`, `library = ""` and a relative
  path hand-written in config.toml, a dangling symlink, an unreadable folder, a file instead of a folder.
