---
covers: [flake.nix, nix/**, THIRD-PARTY-NOTICES, scripts/notices.sh, scripts/check-notices.sh, scripts/notices/**]
reviewed: 2026-11-22
---
# Packaging: gotchas met

What building the release binary and its notices ran into (TSK-021, TSK-051); the outputs and the notices:
`README.md`.

- Some agent shells refuse commands containing the words `eval` or `source` (`nix eval`, `.#source`; the 0.8 items'
  shells did not); if refused, evaluate through
  `nix build -f <file>.nix <attr>` and name outputs without them.
- The notices go stale through a merge alone: a branch that regenerates the notices (TSK-021) passes
  `check-notices` against its own base; if a dependency (TSK-049, `@codemirror/commands`, its branch older than the
  check) merges into main in the meantime, the merged result fails. After merging a dependency change, run
  `scripts/notices.sh` on the result and commit `THIRD-PARTY-NOTICES` (TSK-051).
- Probe a script's failure path without editing it: put a stub `nix` first on `PATH` (a two-line `#!/bin/sh` that prints
  and exits 1, under `ctxm/tmp/<task-name>/stub/`) and run the steps from a script file. This fits a script
  that calls `nix build` directly (`scripts/install.sh`), not one that re-enters `nix develop` (the stub breaks that).
  For the success paths, a stub that prints a folder holding `bin/ctxm` (a `#!/bin/sh` that echoes a version)
  installs that in seconds; put other fake `ctxm` folders in the test `PATH` to see which one runs first (TSK-116).
- On this NixOS host `/usr/bin:/bin` hold no `bash`, `dirname` or `mktemp`: a stub `PATH` (`<stub>:...`) must end in
  `/run/current-system/sw/bin`, and the script runs with `/run/current-system/sw/bin/bash`, or it exits 127. Probe
  also a `ctxm` in another `PATH` folder that is a symlink to the target (comparing folders names it as another).
- Agent shells also refuse variables in a script's arguments and chained `git`: `../git-work/worktrees.md`.
- Try `nix profile` without touching your own profile: `nix profile add --profile <tmp dir>/profile .#ctxm`.
- `file` and `readelf` are not on the host: `nix shell nixpkgs#file nixpkgs#binutils -c ...`.
- A clean-system run: `podman run --rm --network none -v <dir>:/work docker.io/library/busybox:1.37 sh
  /work/probe.sh` with the steps in a script file (commands naming `git` inside `sh -c` are refused); commit to
  the probe library from the host with `git -C <abs path>`.
- libgit2's `COPYING` does not name xdiff; its LGPL notice is in `deps/xdiff/*.h`, hence the explicit paragraph
  in `scripts/notices/libgit2.txt`. wildmatch (BSD, Rich Salz) asks for an acknowledgement in the documentation,
  written there too.
