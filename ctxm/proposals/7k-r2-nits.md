# 7K r2 nits
Proposed by: inspector, task `REQ-010-7K-probe-tools` r2 (0 blocking).

- `scripts/probe-terminal-colour.sh:115`, `scripts/probe-0.7-project.sh:65, 93`, `scripts/lib/released-ctxm.sh:40`: a `=` in the checkout's path or `CTXM_BINARY` makes `env` take the path for an assignment (as `budget.sh:94-96` avoids). Main: 7M's brief names this.
- `docs/scripts.md:157, 161-162, 250`, `probe-tools.md:46-47`: "writes only under `.cache/`" holds only while no ctxm argument names a place outside; a relative path is read from the run's empty home
- `scripts/probe-0.7-project.sh:52-57`: the shared fixture binary is started after cargo's lock is released
- `docs/scripts.md:159-160`, `probe-tools.md:29, 46-47`: cargo reads and locks the caller's `~/.cargo`; cargo and nix are not started under `env --ignore-environment`
- `probe-terminal-colour.sh:85-93`: `show_run` does five things and leaves `COLOURS` for its callers
- Docs: `helpers.md` should say `env` takes a path holding `=` for an assignment
