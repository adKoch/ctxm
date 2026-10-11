---
id:
title: The on-disk executable test cannot tell a forced 0o755 from the umask formula
status: proposed
requirement: REQ-001
release: 0.1
scope: [crates/library-git/src/tests/modes.rs, wiki/pages/testing/git-writer-probes.md]
found_by: [TSK-025 reviewer]
approved_by:
---
## Goal
Compare each executable with a plain file from the same copy — `mode(check.sh) == mode(notes.md) | (mode(notes.md) &
0o444) >> 2` — so the test holds at any umask and fails if someone forces 0o755 again (probe M6 passed undetected).
Same assertion in the probe page. (Can be bundled with `staged-path-copy-test-isolate-index`.)
