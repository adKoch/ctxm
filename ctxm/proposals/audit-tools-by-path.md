# Proposal: the audit shell exports its tools' paths
From: foundation-worker, task REQ-012-1C-audit-script (2026-11-21). Needs a `flake.nix` change (waits on flake-split-nix-files).

Proposed: the `audit` shell exports the paths of `cargo-audit` and `osv-scanner`, and the audit starts them by path. Why: they are found on `PATH` today; needs a `flake.nix` change.
