---
covers: [crates/cli/**, tests/e2e/tests/cli_*.rs]
reviewed: 2026-10-11
---
# Probing the `ctxm` binary

How to probe the built `ctxm` binary from outside: isolated runs, colours, closed pipes and exit codes.

- Isolate every run: `env -i HOME=<temp> PATH=... <vars> target/debug/ctxm ...`; never the owner's HOME or XDG dirs.
- A real terminal without a test harness: `script -qec "<command>" /dev/null | cat -v` shows the ANSI codes
  (`^[[31m`); compare with `NO_COLOR=1`, `NO_COLOR=` (empty means colour stays on) and `--porcelain`.
- **Output errors:** every command must end quietly or with a plain `error:` line when stdout cannot be written. Run
  `ctxm templates | head -1` against a library with a few thousand templates (closed pipe) and `ctxm ... >/dev/full`
  (disk full). A command that prints with `println!` panics in both and exits 101, outside the fixed codes 0-3
  (ADR-014); output goes through `Output::line` (`../../cli/output-and-exit-codes.md`).
- **Hostile names:** the git adapter drops template folders whose names hold control characters, and the core refuses
  such fragment, target and variable names with an escaped error, so the CLI's own escaping is reached only by
  variable values and combining marks. Test the porcelain and the preview with the same value: they can disagree
  (`'` against `\'`).
- **Escape tables in docs:** check them against real output with NBSP, U+3000, a combining mark, a private-use and an
  unassigned code point; `char::escape_debug` escapes all of these as `\u{X}`.
- **Library location edge cases**, one run each: relative `CTXM_LIBRARY` with `-C`, `library = ""` and a relative path
  hand-written in config.toml, a dangling symlink, an unreadable folder, a file instead of a folder.
- **Rollback of a create:** `Path::exists()` follows symlinks, so a dangling symlink at (or above) the location looks
  missing; a rollback that then runs `remove_dir_all` on it deletes the user's symlink (TSK-027, round 2). Probe
  `ln -s nowhere lib; CTXM_LIBRARY=lib ctxm library init; ls -la lib`. Decide "existed before" with
  `symlink_metadata` and never remove a symlink; the same holds for the project files adapter
  (`../../core/history/write-refusals.md`).
- **Escaping equivalence:** for every char alone and after a letter, `format!("{s:?}")` equals `char::escape_debug`
  except `'` (Debug leaves it, `escape_debug` writes `\'`); both already write the core's hidden list (Cf,
  U+2028/2029, BOM) as `\u{..}`. `str::escape_debug` escapes grapheme-extending chars only at the start. Probe: copy
  the functions into a small `main.rs`, loop over `0..=0x10FFFF` (seconds).

- **Managed project by hand:** to probe a command that reads history without `apply`, write `.ctxm/ctxm.lock`
  (`version = 4`, `[values]`, `[[templates]]` name/source/commit, `[[files]]` path/template/merge_type/executable/
  base=false, and `conflicted = true` for a file an update left conflicted; version 1 has no `conflicted`, versions
  1 and 2 no `base_executable`, the original's flag written with `base = true`; 1 to 3 no `folders`)
  and `.ctxm/rendered/<path>` copies; then edit, delete, `chmod 000` or symlink files and run with `-C`.

- **Commands that ask (`ctxm apply`):** the agent's Bash leaves stdin open, so without a redirect the question
  waits until the 120 s timeout and the run moves to the background. Give it input: `printf 'd\nn\n' | ctxm ...`, or
  `</dev/null` for end of input. Stop a stuck run by its PID (`pgrep -af "target/debug/ctxm -C"`, then `kill <pid>`).
- "The project changed while the question waited": `( sleep 0.5; echo edited > proj/f; echo y ) | ctxm apply t`.
- An injected write failure that is easy to undo: `chmod 555` on a folder a target goes into (`.git/hooks`).
- Fragments are rendered only when the entry says so; `{{ x }}` in a plain fragment is copied as is.
