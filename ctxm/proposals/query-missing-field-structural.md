# query-missing-field-structural

Proposed by: problem-solver, task REQ-010-4Kb-server-followups (fix r1).

Proposed: classify a missing query field structurally instead of by `ends_with("missing field `…`")` (finding 4), for example by checking the contract's or `T`'s required names against the given fields before deserializing. Why: a serde or axum wording change would otherwise silently turn "missing" into "unreadable".
