# Sweep leftover /tmp/ctxm-browser-* folders
Proposed by: foundation-worker, task REQ-012-2J-browser-pipe (2026-11-22)

Proposed: a sweep of `/tmp/ctxm-browser-*` folders that no running process names, at the start of `scripts/browser-check.sh` or as a script; a KILL of the check leaves them and nothing removes them.
