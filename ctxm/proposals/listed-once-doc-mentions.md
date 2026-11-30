# ListedOnce named in two doc comments
Proposed by: standard-worker, task `REQ-010-7B-core-library-nits`.

`crates/core/src/update/tests/listed_once.rs:2` and `crates/core/src/library/releases/all.rs:2` still name the type `ListedOnce` where `read_listed_once` is the entry point. They are doc comments outside this item's file list.
