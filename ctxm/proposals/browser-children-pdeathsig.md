# Proposal: children end with the browser check's process
From: foundation-worker, task REQ-012-1D-browser-drivers (2026-11-21). For the owner (a flake tool).

Proposed: make `ctxm serve` (and the browser, if the port stays) end with the check's process, for example `setpriv --pdeathsig` from `pkgs.util-linux` in the `browser` shell. Why: a `kill -KILL` of the check's Node process leaves two servers, two browsers and four loopback listeners (probe b8). It is a flake tool, so the owner's decision.
