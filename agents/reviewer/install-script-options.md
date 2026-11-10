# install.sh option checks (TSK-123 review, 2026-11-10)
- `scripts/install.sh --help`, `-h` and any `-*` argument exit before `nix build` and before any mkdir, so they can be
  checked in seconds from an empty temp folder (e.g. `agents/reviewer/tmp-task/run`) without Nix: `ls -A` after the
  runs must show nothing new.
- `--` and a bare `-` are refused as unknown options; a folder named `-x` is given as `./-x`.
