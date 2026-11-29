# Server probes without curl
Proposed by: problem-solver, task `REQ-010-7A-commit-pin-one-route` fix round 1.

Add `curl` to the flake, or rewrite `wiki/pages/testing/probes/server-probes.md` around bash `/dev/tcp`. Why: the wiki's server-probe recipe calls a host tool (nix rule 1). A new flake tool is the owner's.
