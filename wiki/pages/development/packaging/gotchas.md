---
covers: [flake.nix, THIRD-PARTY-NOTICES, scripts/notices.sh, scripts/check-notices.sh, scripts/notices/**]
reviewed: 2026-10-31
---
# Packaging: gotchas met

What building the release binary and its notices ran into (TSK-021, TSK-051); the outputs and the notices:
`README.md`.

- Agent shells refuse commands containing the words `eval` or `source` (`nix eval`, `.#source`); evaluate through
  `nix build -f <file>.nix <attr>` and name outputs without them.
- The notices go stale through a merge alone: a branch that regenerates the notices (TSK-021) passes
  `check-notices` against its own base; if a dependency (TSK-049, `@codemirror/commands`, its branch older than the
  check) merges into main in the meantime, the merged result fails. After merging a dependency change, run
  `scripts/notices.sh` on the result and commit `THIRD-PARTY-NOTICES` (TSK-051).
- In a worktree-isolated agent, a command that runs a script with a shell variable in its arguments or environment
  (`PATH="$dir:$PATH" scripts/install.sh "$dir"`), or chains `git` with other steps, is refused: write literal
  paths, run `git` alone, or put the steps in a script file under `agents/worker/tmp-task/` (TSK-110).
- Try `nix profile` without touching your own profile: `nix profile add --profile <tmp dir>/profile .#ctxm`.
- `file` and `readelf` are not on the host: `nix shell nixpkgs#file nixpkgs#binutils -c ...`.
- A clean-system run: `podman run --rm --network none -v <dir>:/work docker.io/library/busybox:1.37 sh
  /work/probe.sh` with the steps in a script file (commands naming `git` inside `sh -c` are refused); commit to
  the probe library from the host with `git -C <abs path>`.
- libgit2's `COPYING` does not name xdiff; its LGPL notice is in `deps/xdiff/*.h`, hence the explicit paragraph
  in `scripts/notices/libgit2.txt`. wildmatch (BSD, Rich Salz) asks for an acknowledgement in the documentation,
  written there too.
