# Template name part exactly "."
Proposed by: inspector, task `AD-REQ-009-F1-collector-tidy` r1.

A saved test or tester case for a template name with a part that is exactly `.` (`a/./b`, `./a`, bare `.`). The rule is now carried by `endswith(".")` alone and nothing pins it for that part.
