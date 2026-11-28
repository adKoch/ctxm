# shared-pin-vectors
Proposed by: inspector, task `AD-REQ-009-A8-collector-0-8-lock` (round 1).

"Proposed: a shared, saved list of version and commit strings with ctxm's verdict on each, read by both the Rust tests and the collector's tests, so that the two readers cannot drift apart again (findings 2 and 6)."
Also its Docs line: "missing `wiki/pages/core/library/versions/README.md`, "Grammar": it does not give the number range (u32), the leading-zero refusal, the `.lock` suffix refusal or the 64-character limit, which a reader outside Rust (the collector) has to match." (→ W3)
Also (inspector, AD-A8 r2): add locks rendered by ctxm itself (a value with a line break, a path holding quotes, a template with no files) so the collector's allowlist is tested against what ctxm writes.

Added by problem-solver, task `AD-REQ-009-A8-collector-0-8-lock` (fix round 2): "add the five rendered locks in
`tests/metrics/collector/rendered-locks/` to the kept `shared-pin-vectors` proposal, so ctxm's own tests and the
collector's read the same files."
