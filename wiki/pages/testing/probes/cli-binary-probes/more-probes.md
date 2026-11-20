---
covers: [crates/cli/**, crates/core/src/history/**, tests/e2e/tests/cli_*.rs]
reviewed: 2026-11-18
---
# Probing `ctxm`: rollback, escaping, history by hand and questions

Probes for a create's rollback, the escaping of names, a project with a history written by hand, and commands that ask.
The first probes (isolation, output, library location): `README.md`.

- **Rollback of a create:** `Path::exists()` follows symlinks, so a dangling symlink at (or above) the location looks
  missing; a rollback that then runs `remove_dir_all` on it deletes the user's symlink (TSK-027, round 2). Probe
  `ln -s nowhere lib; CTXM_LIBRARY=lib ctxm library init; ls -la lib`. Decide "existed before" with
  `symlink_metadata` and never remove a symlink; the same holds for the project files adapter
  (`../../../core/history/project-files/write-refusals.md`).
- **Escaping equivalence:** for every char alone and after a letter, `format!("{s:?}")` equals `char::escape_debug`
  except `'` (Debug leaves it, `escape_debug` writes `\'`); both already write the core's hidden list (Cf,
  U+2028/2029, BOM) as `\u{..}`. `str::escape_debug` escapes grapheme-extending chars only at the start. Probe: copy
  the functions into a small `main.rs`, loop over `0..=0x10FFFF` (seconds).

- **Managed project by hand:** to probe a command that reads history without `apply`, write `.ctxm/ctxm.lock`
  (`version = 6`, `[values]`, `[[templates]]` name/source/commit, `[[files]]` path/templates (a list)/merge_type/
  executable/base=false, and `conflicted = true` for a file an update left conflicted; version 1 has no `conflicted`,
  versions 1 and 2 no `base_executable`, the original's flag written with `base = true`; 1 to 3 no `folders`, 1 to 4
  `template` not `templates`: `../../../core/history/ctxm-folder/lock.md`)
  and `.ctxm/rendered/<path>` copies; then edit, delete, `chmod 000` or symlink files and run with `-C`.

- **Commands that ask (`ctxm apply`):** the agent's Bash leaves stdin open, so without a redirect the question
  waits until the 120 s timeout and the run moves to the background. Give it input: `printf 'd\nn\n' | ctxm ...`, or
  `</dev/null` for end of input. Stop a stuck run by its PID (`pgrep -af "target/debug/ctxm -C"`, then `kill <pid>`).
- "The project changed while the question waited": `( sleep 0.5; echo edited > proj/f; echo y ) | ctxm apply t`.
- An injected write failure that is easy to undo: `chmod 555` on a folder a target goes into (`.git/hooks`).
- Fragments are rendered only when the entry says so; `{{ x }}` in a plain fragment is copied as is.

## `template add <folder>` (TSK-109)
- An isolated sandbox: `env -i HOME=<tmp> PATH=/usr/bin:/bin CTXM_LIBRARY=<tmp>/lib` plus the `GIT_AUTHOR_*` and
  `GIT_COMMITTER_*` variables, then `target/debug/ctxm`: `library init`, `template new base`, and add folders holding a
  newline in a name, a `chmod 000` file, `.`, `./x/`, `x/../y` and a dangling link.
- `ctxm show` prints no CAN RUN CODE marks; only the add and apply output does.
