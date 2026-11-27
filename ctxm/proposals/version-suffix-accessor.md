# version-suffix-accessor
Proposed by: foundation-worker, task `REQ-010-3E-release-plan` (submission, 2026-11-27).

Proposed: `Version::suffix()` in `version.rs`, so `version_check.rs` stops reading the suffix back from the printed version, because only the version module should know its spelling.
