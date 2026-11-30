---
covers: [scripts/probe-0.7-project.sh, scripts/probe-terminal-colour.sh, scripts/lib/probe-runs.sh, scripts/lib/budget.sh, scripts/lib/budget-run.sh]
reviewed: 2026-11-30
---
# What a probe tool starts and reads

Which programs a probe tool starts under an empty environment, what it does with an argument that names a path, and how
`env` reads a path.

- `env --ignore-environment` starts the `ctxm` under probe, `script` and the other programs the probe itself runs, each
  with an empty home of the run. `cargo` and `nix` are not started so: they are the build's and read the caller's
  `~/.cargo` and the store (`docs/scripts.md`, Probe tools, says the same of the machine's own writes).
- An argument of `scripts/probe-terminal-colour.sh` that names a path is passed to `ctxm` as it is. `ctxm` runs in the
  run's home, so an absolute path reaches the place it names and a relative one is read from that home, not from the
  caller's folder. `ctxm` runs four times (on a terminal, with `NO_COLOR=1`, with an empty `NO_COLOR`, through a pipe),
  each time with the same arguments.
- A path that holds `=` is taken by `env` for an assignment, not for the command. The budget starts the run with the
  command `bash` and `exec` takes the script's own path as it is (`scripts/lib/budget.sh`, `budget-run.sh`), so a
  checkout path with `=` in it works; a new use of `env` on a path puts `bash` or `command` first.
- The colour probe judges only the runs where no colour may show; what a terminal shows depends on the command.
