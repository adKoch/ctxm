# Collector tool line: compare the bash version
Proposed by: problem-solver, task `AD-REQ-009-F2-library-check-tidy` fix round 1.

The lint compares the bash version on the tool line ("4.4 or later") with the collector's check, because the minimum is written in `tools.sh`'s `require_tools` as a literal and nothing keeps the line's version in step with it (making it a constant in `tools.sh` would let the lint read it).

Also noted (Docs): no read-only ctxm command prints only the resolved library path. Main: `ctxm config library` prints the configured path, but not one from `CTXM_LIBRARY` or the default.
