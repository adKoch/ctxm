# Close the early-KILL window of setpriv's children (owner)
Proposed by: foundation-worker, task REQ-012-2J-browser-pipe (2026-11-22)

Proposed: close the early-KILL window by checking the parent after `setpriv` has run (for example a shell by store path that compares `$PPID` with the check's PID and then execs the program); it needs a program exported by path from `nix/` and the owner's word, because today a KILL about 1 ms after a `ctxm serve` starts leaves it listening.
