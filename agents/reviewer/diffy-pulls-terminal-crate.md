# diffy pulls a terminal crate into the core

Found in TSK-002 review (2026-10-11). `diffy` 0.4.2 depends on `nu-ansi-term` (ANSI colours for its patch
formatter) unconditionally; it has no feature to turn it off. So `ctxm-core` now has a terminal-styling crate in its
dependency tree, although `crates/core/src/lib.rs` says the core depends on no terminal crate (ADR-002). The core
code never calls it; it is a transitive dependency of an approved crate.
Candidate home: wiki/pages/architecture/workspace.md (Crates) — say that transitive deps of approved crates are
accepted, or that this one is.

# Line-based comparisons and CRLF

`str::lines()` strips `\r\n`, but `split_inclusive('\n')` + `trim_end_matches('\n')` leaves `\r`. Comparing the two
(as TSK-002's duplicate-line skipping did) misses duplicates in CRLF files. Check line-ending handling whenever
lines from two sources are compared.
Candidate home: wiki/pages/core/formats/README.md or development/rust-workspace.md.
