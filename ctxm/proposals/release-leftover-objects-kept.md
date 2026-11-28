# release-leftover-objects-kept

Proposed by: inspector, task REQ-010-4Ka-release-store-core (inspection r1).

Proposed: decide whether a refused or stopped release may leave objects behind, and put the object store into the adapter's `Kept` or word `ContractSide::Kept` accordingly, because "nothing changes" does not see them (T-3 observation 3).
