# audit-comments-after-2i
Proposed by: inspector, task `REQ-012-2I-shell-flake-hash` (inspection r1, 2026-11-27).

Proposed: update the comments in `scripts/audit.sh` lines 10 and 61 ("one entered before a refresh does not", "a shell
entered before a refresh is refused"): after 2I, `ensure_named_shell` enters such a shell again first; the file is
outside 2I's scope.
