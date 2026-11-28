# contract-cases-rule-line

Proposed by: inspector, task REQ-010-4Ka-release-store-core (inspection r1).

Proposed: a line in the rust rules (template-managed, so the owner's) and ADR-023 saying that shared contract cases are case files, not doubles, loaded with `#[path]` and placed in `tests/` while running as unit tests, because rules 13-15 read against it today.
