# e2e-fixed-signing-second

Proposed by: problem-solver, task REQ-010-4Kc-e2e-fixtures (fix r1).

Proposed: give `LibraryRepo::commit_all` callers that pin the head (`coding_released` and `cli_pin_object_ids`' sandboxes) a fixed signing second, so their ids, and the helpers' rare five-digit refusal, no longer follow the clock. It reaches far beyond this item's fixtures and could change tests that order commits by time, so it was not done here.
