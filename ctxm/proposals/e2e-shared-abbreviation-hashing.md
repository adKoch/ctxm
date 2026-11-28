# e2e-shared-abbreviation-hashing

Proposed by: foundation-worker, task REQ-010-4Ka-release-store-core (report 1).

Proposed: move `shared_abbreviation` in `tests/e2e/tests/git_adapter_commit_prefixes.rs` onto the `lock_pins` digit helpers (4Kc), because it writes hundreds of objects where hashing writes one.
