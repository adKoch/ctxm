---
id:
title: The staged-path copy refusal test does not isolate the index check
status: proposed
requirement: REQ-001
release: 0.1
scope: [crates/library-git/src/tests/copy_index.rs]
found_by: [TSK-022 reviewer]
approved_by:
---
## Goal
`a_path_staged_elsewhere_after_the_index_was_loaded_refuses_the_copy` passes on the pre-fix code too: the staged file
is still on disk, so the working-tree check refuses first. Remove the file from disk after staging it (status
`INDEX_NEW | WT_DELETED`) so the test proves the fresh-index occupancy check; the reviewer's `stagedonly` probe shows
the expected result (refused, the user's entry kept).
