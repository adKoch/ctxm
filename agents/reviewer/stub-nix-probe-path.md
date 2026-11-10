# Stub-nix probes of scripts/install.sh on this host (TSK-116 review, 2026-11-10)

- The host is NixOS: `/usr/bin:/bin` hold no `bash`, `dirname`, `mktemp`. A probe PATH like
  `<stub>:/usr/bin:/bin` exits 127. Use `<stub>:...:/run/current-system/sw/bin` and run the script with
  `/run/current-system/sw/bin/bash`.
- A success stub `nix` that echoes a folder holding `bin/ctxm` (a `#!/bin/sh` echoing a version) runs all
  report branches in under a second; write the cases into one probe script file (agent shells refuse variables
  in arguments).
- Edge worth probing in PATH-reporting code: a `ctxm` in another PATH folder that is a symlink to the target's
  `ctxm` (comparing folders, not binaries, names it as "another ctxm").
