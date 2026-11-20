# Proposal: split flake.nix into nix/*.nix
From: foundation-worker, task REQ-012-1B-flake-audit-chromium (2026-11-20).

Proposed: split `flake.nix` into `nix/*.nix` files (advisories, shells). Why: 278 of 300 lines (289 after round 2), and the next shell or input will pass the limit.
Also proposed by: reviewer, task REQ-012-1B-flake-audit-chromium round 1 (2026-11-20).
