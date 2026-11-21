# Proposal: the 1G inspector's round-2 nits (budget watch and default-shell check)
From: inspector, task REQ-012-1G-checks-followup round 2 (2026-11-21). Merged as is (nothing blocking); for main to place.

- A. `scripts/lib/budget-run.sh:56-75`: TERMs repeated more often than every 5 s keep the watch from ever killing; with the holder killed, the run is left for good (trigger: a member with `trap 'kill 0' TERM`; none in `scripts/` today). `docs/scripts.md:54-57` does not hold for it.
- B. `scripts/check-default-shell.sh:44-45, 81, 189-190`: the control proves the stand-in sets differ by path, not by date; on a host Nix that does not date a `path:` input from mtime, a `_DAY` read alone would pass unseen.
- C. `scripts/lib/common.sh:23-27`: `ensure_devshell` clears `CTXM_ENTERED_SHELL` whatever its value (loop if a script calls both helpers for a shell that does not name itself).
- D. `scripts/lib/common.sh:57-59`: the refusal's advice is wrong for `ensure_named_shell default` and for a host-exported `CTXM_ENTERED_SHELL`.
- E. `scripts/check-default-shell.sh:163-166`: comment and page say the helper enters "until" `CTXM_SHELL` names it; "none" wording; unescaped value; a shell named `none` passes.
- F. `scripts/check-default-shell.sh:105-112`: `require_stand_ins_placed` also writes a file; step-down order; file at 200 lines.
- G. `scripts/check-default-shell.sh:171-174, 186`: `|| true` swallows grep errors; derivation lists paired by line position.
- H. `default-shell-check.md:11`: the store also gets the derivations' sources.
- Docs: `CTXM_ENTERED_SHELL` and its refusal are in no doc; `default-shell-check.md` lines 11, 20-21; `docs/scripts.md` 54-57 (A); `docs/setup.md` missing the audit and browser shells.
