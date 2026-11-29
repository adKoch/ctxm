# unapply-identifier-0-6-claim

Proposed by: reviewer, task REQ-010-4N-library-read-nits (review r1).

Proposed: record that the unapply plan identifier changed between v0.6.0 and 0.7, and either fix the wording in the three places above or find the input that changed the hash. A 0.6 plan's identifier was not kept, and anything that stored one would break.
Also proposed by: inspector, REQ-010-4N inspection r2: Proposed: trace why the same unapply of a project without a layer gets two identifiers from a v0.6.0 build and the 0.8 builds under one tag, then bump the tag or correct the rule at `crates/core/src/unapply/identity.rs:12` and drop the "cause not traced" wording in the comment and the page, because code and wiki now record an unexplained fact.
