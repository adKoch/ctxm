# Widen 3D's scope so flatten reads releases
Proposed by: foundation-worker, task REQ-010-3B-versions-port (2026-11-22)

Proposed: widen 3D's scope (or add an item before it) so flatten's callers pass a `ReleaseStore` and `apply/fragments.rs` reads a versioned entry's fragments at its release's commit — why: 3D's listed files (`flatten.rs`, `flattened.rs`, `lineage.rs`) cannot do either, and without the second a released version's fragments change when the library is edited.
