# One set of ReleaseStore contract cases for double and adapter
Proposed by: inspector, task REQ-010-3C-git-tags r1 (2026-11-22)

Proposed: one set of `ReleaseStore` contract cases run against both `MemoryLibrary` and `GitLibrary` — the double and the adapter already differ on ambiguity (finding 3), and multi-component rule 12 wants a behaviour tested on each side.

Also (foundation-worker, `REQ-010-3G-git-release`, 2026-11-27): run one set of release-write contract cases against both the in-memory double and the git adapter.
