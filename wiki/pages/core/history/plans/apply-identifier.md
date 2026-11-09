---
covers: [crates/core/src/apply/identity.rs, crates/core/src/apply/**]
reviewed: 2026-10-12
---
# The apply plan identifier

Part of `apply-plan.md` (TSK-014). `ApplyPlan::id` is hex SHA-256 (`sha2`) over a version tag, the request, every
fragment, every target's bytes before, and the write plan, each field length prefixed. The same inputs give the same
id on any build; any change gives another. Cryptographic, so the `--yes` rule (`../update-and-unapply.md`) holds
against a library that changes between the dry run and the run.

- Update, unapply and resolve plans build their ids the same way (`apply::identity::Fingerprint`) with their own
  version tags: `update-plan.md`, `unapply-plan.md`, `../resolve.md`.
- In a resolution plan (`../resolve.md`) dropping the path, the lock before, the content or the write plan survives
  the same way; only the file on disk is caught alone (TSK-046 review).
- An input derived from text already hashed (for example `clears_executable`) can be dropped without any test
  failing: by construction, not a gap (`../../../testing/probes/mutation-and-mode-probes/README.md`).
