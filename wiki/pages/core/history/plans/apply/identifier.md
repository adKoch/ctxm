---
covers: [crates/core/src/identity.rs, crates/core/src/apply/identity.rs, crates/core/src/apply/**]
reviewed: 2026-11-29
---
# The apply plan identifier

Part of `README.md` (TSK-014). `ApplyPlan::id` is hex SHA-256 (`sha2`) over a version tag, the request, every
fragment, every target's bytes before, and the write plan, each field length prefixed. The same inputs give the same
id on any build; any change gives another. Cryptographic, so the `--yes` rule (`../../update-and-unapply.md`) holds
against a library that changes between the dry run and the run.

- `identity::Fingerprint` (`crates/core/src/identity.rs`) is the one hash every plan identifier is built with: each
  field goes in with its length first. `apply/identity.rs` adds the apply-only fields (request, fragment, target).
- Update, unapply and resolve plans build their ids the same way (`identity::Fingerprint`) with their own
  version tags: `../update/README.md`, `../unapply-plan/README.md`, `../../resolve.md`.
- A tag bumped only to refuse old identifiers (0.7, ADR-022: `ctxm update plan 2`, `ctxm apply plan 2`) can show
  that nothing else moved: capture an id before the change, run the changed code with the old tag, and compare
  (TSK-153 and TSK-154 did; a first apply hashes as with tag 1).
- A template added to a project's templates is an `UpdatePlan` (`../update/whole.md`), so its id is an update's.
- In a resolution plan (`../../resolve.md`) dropping the path, the lock before, the content or the write plan survives
  the same way; only the file on disk is caught alone (TSK-046 review).
- An input derived from text already hashed (for example `clears_executable`) can be dropped without any test
  failing: by construction, not a gap (`../../../../testing/probes/mutation-and-mode-probes/README.md`).
