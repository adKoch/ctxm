# Code-point writer: the inspector's round-2 nits (not blocking)
Proposed by: inspector, task `REQ-012-7M-code-point-writer` (inspection 2, `ctxm/tmp/REQ-012-7M-code-point-writer/inspection-2.md`, items a-g).

Left open when 7M merged, nothing blocking. From the inspection, verbatim headings:
a. "a stop leaves the target as it was" now depends on where `.cache/` is.
b. a read-only folder is still not refused by the script.
c. `main` now holds one concrete check among its delegating calls (clean-code 2).
d. an argument is now echoed at full length.
e. three cases now depend on where and as whom the tests run.
f. the file is at 194 lines by packing.
g. the `catches:` clause "leaves a file beside it" cannot be shown by the test.
