---
covers: [crates/cli/src/commands/unapply/**, crates/core/src/unapply/**]
reviewed: 2026-10-12
---
# Probing `ctxm unapply`

Learned in the TSK-036 review. Setup for isolated runs: `../cli-binary-probes/README.md`. Rules of the history after an
unapply:
`../../../core/history/plans/unapply-plan/README.md`.

- Probe a request that releases a template's last file in each form (`unapply`, `unapply <file>`, `--take-original
  <file>`), then check `ctxm status`, the registry and `ctxm update --dry-run` against a newer library commit: the
  template must be gone from the history and the registry, or an update plans it all again. A held file keeps its
  template listed.
- A way to get a held file: apply, edit the template's part of a Markdown file (`Keep(Conflict)`), `ctxm unapply`,
  then `ctxm unapply --take-original <file>`.
- Keep a copy of the applied project and of `HOME` to reset from, and take a snapshot (`find -printf '%p %m %s'`
  plus `md5sum` of each file) before each refused or declined run.
- After a reset that recreates the project folder, `cd` into it again: the shell's old directory is gone and every
  relative edit silently misses.
- Folders (TSK-045, `../../../core/history/project-files/created-folders.md`): after a full unapply list folders too
  (`find -type d`),
  not only files; vary a folder the user had empty, one with their file, one filled after the apply, and a lock
  written before version 4 (its unapply leaves every folder).

## Harness on this host (NixOS, TSK-045 review)
- `/bin/bash` and `/usr/bin` do not exist: scripts start with `#!/usr/bin/env bash`, and an `env -i` run needs
  `PATH=/run/current-system/sw/bin:$(dirname $(command -v git))`.
- Two files are enough: `setup.sh <dir>` makes `<dir>/home`, `<dir>/proj` and a committed git library `<dir>/lib`
  (`local/templates/<t>/template.toml`, `local/fragments/...`); `ctxm.sh <dir> <args>` runs `env -i HOME=<dir>/home
  XDG_CONFIG_HOME=<dir>/home/config CTXM_LIBRARY=<dir>/lib target/debug/ctxm -C <dir>/proj <args>`. Answer
  questions with `echo y |`. `ctxm update` takes no template name.
- Hostile `folders = [...]` in the lock: `sed -i 's|^folders = .*|folders = [...]|'` on an applied project. Check a
  symlink to an outside empty folder (must stay) and a user's empty folder (removed by design: only empty folders go).
