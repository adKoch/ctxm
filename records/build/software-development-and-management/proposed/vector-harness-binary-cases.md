---
id:
title: Golden vectors cannot hold binary cases
status: proposed
requirement: REQ-001
release: 0.1
scope: [crates/core/tests/vectors/**, tests/vectors/whole-file/**, tests/vectors/README.md, wiki/pages/development/golden-vectors.md]
found_by: [TSK-002 reviewer, TSK-002 worker]
approved_by:
---
## Goal
The harness reads case files as UTF-8 text, so whole-file behaviour on binary files is covered only by unit tests.
Comparing `existing`, `fragment` and `expected` as bytes would let a binary vector prove "never overwritten
silently" for binary files too.
