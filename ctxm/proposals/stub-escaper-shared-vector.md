# stub-escaper-shared-vector

Proposed by: inspector, task REQ-010-4Kb-server-followups (inspection r1).

Proposed: tie the stub's `shownOf` to the core's `escaped` with a shared vector of hostile characters (NUL, a combining mark, an unassigned code point, RLO) read by a Rust test and a web test — the two escapers differ and each side's tests build their expectations from their own escaper.
Also: Proposed: tie the stub's `shownOf` to the core's `escaped` with a shared vector (finding 11, proposal `stub-escaper-shared-vector`). Why: NUL, combining marks and unassigned code points print differently on the two sides.
