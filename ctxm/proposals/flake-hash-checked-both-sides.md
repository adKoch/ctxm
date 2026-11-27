# flake-hash-checked-both-sides
Proposed by: inspector, task `REQ-012-2I-shell-flake-hash` (inspection r1, 2026-11-27).

Proposed: `scripts/check-default-shell.sh`, which already evaluates the named shells, compares each named shell's
`CTXM_FLAKE_HASH` with `print_flake_hash`, so a change to the hashed file set on one side only fails the minimal check
instead of refusing every named-shell script at its first use.
