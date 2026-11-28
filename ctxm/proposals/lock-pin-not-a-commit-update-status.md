# lock-pin-not-a-commit-update-status

Proposed by: foundation-worker, task REQ-010-4Ka-release-store-core (report 1).

Proposed: decide whether `update` and `status` should refuse a lock pin the library does not hold as a commit, because today `update` writes from it and `status` only notes it.
