# library-git-objects-prefix-rule

Proposed by: inspector, task REQ-010-4Kc-e2e-fixtures (inspection r1).

Proposed: give `crates/library-git/src/tests/objects.rs:46-62` the rule the e2e helpers now have, or show its ids are fixed; it still takes the head's first four digits unchecked (`pins.rs:42, 58, 71`, `release_store_contract.rs:66`), which is 4Ka nit 11's assumption in the other copy of the hashing.
