# metrics-jq-shared-seam
Proposed by: inspector, task `AD-REQ-009-B3-compare-setups` (AD-B4 inspection r1, 2026-11-27). Library.

Proposed: one jq seam that takes module folders, shared by the collector's `metrics_jq` and `comparison_jq`, so the
two copies do not drift. It touches the collector's files, outside B3.
