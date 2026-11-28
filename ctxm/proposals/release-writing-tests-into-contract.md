# release-writing-tests-into-contract

Proposed by: foundation-worker, task REQ-010-4Ka-release-store-core (report 1).

Proposed: fold the double's older write tests in `release_writing.rs` (`a_refused_release_changes_nothing`, the stale-plan test) into the shared cases, keeping only the `with_failing_write` part on the double, because they now overlap `writes.rs`.
