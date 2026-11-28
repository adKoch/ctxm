# Collector: admit `_` and a leading `.` in template names
Proposed by problem-solver, task `AD-REQ-009-A8-collector-0-8-lock` (fix round 2).

"decide whether the `tasks.csv` field format should admit `_` (and a leading `.`) so the collector can read every
template name ctxm accepts. It is a format change, so out of scope here."

Added by inspector, task `AD-REQ-009-A8-collector-0-8-lock` (round 3): "add a length limit for a template name to the
`collector-template-name-underscore` proposal, since it already reopens what `tasks.csv` admits for names."

Added by problem-solver, task `AD-REQ-009-A8-followups`: "add the 255-byte cap to the
`collector-template-name-underscore` proposal's scope, so that if `tasks.csv` ever admits more name characters, the cap
and the fingerprint's grammar are reviewed together."
