# one-escaped-cut-core

Proposed by: standard-worker, task REQ-010-4Kb-server-followups (report 1).

Proposed: `crates/core/src/library/error.rs` `escaped_cut` and the CLI's `escaped_within` are the same function now repeated in the server (`request/words.rs`). A public core function, which 4N already plans for `Names::cut`, would let the server drop its copy.
