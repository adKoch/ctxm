# Plan identifiers: inputs derived from hashed text (TSK-040 review, 2026-10-12)

- A plan identifier that already hashes the lock text before cannot be changed by also hashing a value parsed from
  that lock (`base_executable` in `unapply/identity.rs`), nor by a write-mode byte that is a function of hashed inputs
  (`clears_executable` in `apply/identity.rs`). Mutation probes that drop such a line survive by construction; they
  are not a missing test.
- Mutation probe of TSK-040 (10 cases, `ctxm-core` only, 2 rounds of 4 in parallel inside `nix develop`): about
  6 minutes; parallel cases each with their own `CARGO_TARGET_DIR` are the slow part (full core build each).
