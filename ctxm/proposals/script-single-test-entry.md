# script-single-test-entry
Proposed by: standard-worker, task `REQ-012-2I-shell-flake-hash` (submission, 2026-11-27).

Proposed: a `scripts/` entry for running one test file, because `node` is not on the host PATH and the worker ran
`nix develop -c node --test <file>` by hand (clean-code rule 20).
