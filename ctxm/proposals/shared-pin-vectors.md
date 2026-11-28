# shared-pin-vectors
Proposed by: inspector, task `AD-REQ-009-A8-collector-0-8-lock` (round 1).

"Proposed: a shared, saved list of version and commit strings with ctxm's verdict on each, read by both the Rust tests and the collector's tests, so that the two readers cannot drift apart again (findings 2 and 6)."
Also its Docs line: "missing `wiki/pages/core/library/versions/README.md`, "Grammar": it does not give the number range (u32), the leading-zero refusal, the `.lock` suffix refusal or the 64-character limit, which a reader outside Rust (the collector) has to match." (→ W3)
