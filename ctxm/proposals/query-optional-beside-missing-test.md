# Saved case: optional fields with a required one left out
Proposed by: inspector, task `REQ-010-7F-server-query-nits` r1.

A saved contract case in `query_fields.rs` that sends each operation's optional fields with each required field left out and expects `missing query parameter "<name>"`. Why: this is the abuse case the item names, and today no saved test or probe sends it.

Main: goes into 7F's fix round (finding 2 asks for it; a saved test of a boundary refusal, network-security rule 13).
