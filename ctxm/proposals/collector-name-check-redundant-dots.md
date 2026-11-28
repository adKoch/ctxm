# Collector name check: redundant `.` and `..` parts
Proposed by problem-solver, task `AD-REQ-009-A8-followups`: "tidy `is_template_name` in `format.jq`, either by dropping
`. != "."` and `. != ".."` (covered by `endswith(".")`) or by saying in a comment that they mirror ctxm's
`check_relative` on purpose. As written, no test can isolate those two checks."
