# Proposal: an audit shell without the web packages
From: inspector, task REQ-012-1C-audit-script round 1 (2026-11-21). For the owner (a flake change; waits on flake-split-nix-files).

Proposed: an `audit` shell that holds only the two tools, Node and the advisory data, not the web packages. Why: a changed npm lock could then be audited offline and before its packages are fetched (finding 3); it needs a `flake.nix` change, so it is the owner's decision.
