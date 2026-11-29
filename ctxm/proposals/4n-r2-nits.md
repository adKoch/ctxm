# 4n-r2-nits

Proposed by: inspector, task REQ-010-4N-library-read-nits (inspection r2). Four nits, nothing blocking; quoted verbatim.

## Findings

1. **(nit)** `WT/crates/core/src/library/status/warning.rs:94-98`: the fallback `error.message(Names::OneLine)` returns a `Store` error's text as it is, so the "one line" its doc promises no longer holds for that arm.
   - Round 1 escaped the whole reason.
   - Unreachable through `listed`, which lets only three variants in. But `LibraryWarning::Unreadable` is a public variant anyone can build.

2. **(nit)** `WT/crates/core/src/unapply/identity.rs:57-58`: the comment "A 0.6 plan's identifier still differs from a v0.6.0 build's, for another cause" records an untraced fact in product code and is hard to read.
   - `WT/wiki/pages/core/history/ctxm-folder/own-layer-unapply.md:21-22` says "for a cause not traced here".
   - The tag is `ctxm unapply plan 2` in both builds (the v0.6.0 checkout in the workspace agrees), while `identity.rs:12` says the tag is bumped whenever what is hashed changes. The wording is now true, but the rule and the fact disagree; see the first proposal.

3. **(nit)** `WT/crates/core/src/library/tests/library_status/unversioned.rs:101-104`: the new N1 test asserts with `contains`, where every sibling asserts the whole list. A second, wrong warning beside the right one would pass.

4. **(nit)** `WT/crates/core/src/library/releases/listed_once.rs:26, 32`: `ListedOnce` and `ListedOnce::of` stay `pub(crate)` though only `read_listed_once` in the same file uses them now. The doc comments at `library/status.rs:30`, `update/scope.rs:67` and `releases/store.rs:28` still send a reader to `ListedOnce`, not to the entry point.

