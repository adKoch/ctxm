# Probing a script's failure path without editing source (TSK-110 review)

- A script that calls `nix build` directly (no `ensure_devshell`, e.g. `scripts/install.sh`) can be made to "fail
  the build" by putting a stub `nix` first on PATH: a two-line `#!/bin/sh` file that prints and `exit 1`, in
  `agents/reviewer/tmp-task/stub/`. No source edit, no revert needed.
- Put the steps (`PATH=<stub>:$PATH scripts/install.sh <dir>`, `sha256sum` before/after) in a probe script file and
  run it with `bash probe.sh`: variables in a script's args/env are refused on the command line in agent shells.
- Does not work for scripts that re-enter `nix develop`: the stub would break the re-entry, not the build step.
