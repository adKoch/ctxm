# Probing `ctxm unapply` (TSK-036 review, 2026-10-12)

- Single-file requests (`unapply <file>`, `--take-original <file>`) never drop the template from the history, even
  when they release its last file: the lock stays with `files = []`, `.ctxm/` stays, the registry still lists the
  project, and `ctxm update` then plans the whole template again (create/modify every file). Probe: apply, edit the
  template's part of a Markdown file (held as `Keep(Conflict)`), `ctxm unapply`, `ctxm unapply --take-original
  <file>`, then `ctxm status`, the registry and `ctxm update --dry-run` against a newer library commit.
- A quick isolated setup: a wrapper script `env -i HOME=<tmp>/home PATH=/usr/bin:/bin CTXM_LIBRARY=<tmp>/lib
  NO_COLOR=1 target/debug/ctxm -C <tmp>/proj "$@"`, a copy of the applied project and home to reset from, and a
  snapshot (`find -printf '%p %m %s'` plus `md5sum` of every file, hashed) taken before each refused or declined run.
- When the reset removes and recreates the project folder, `cd` into it again: the shell's cwd is gone and every
  relative edit silently misses.
