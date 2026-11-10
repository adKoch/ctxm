---
id:
title: "JSON random-triple probe: reference and mutations miss entries replaced on both sides"
status: became TSK-130
requirement: REQ-005
release: 0.5.1
milestone:
branch:
depends_on: [TSK-125]
scope: [agents/librarian/probes/json-random-triple/**, wiki/pages/testing/probes/json-triple-probes.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-125 worker
approved_by:
---
## Goal
The JSON random-triple probe (`agents/librarian/probes/json-random-triple/`) checks the update against the rule of
ADR-020 amendment 1: its serde_json reference still unions arrays whatever both sides did, so a triple where both
sides replaced one entry differently counts as clean in the reference, and its array mutation only removes the
first entry or appends one, so it almost never produces such a triple. The probe therefore cannot catch a wrong
clean result for that rule, and `json-triple-probes.md` does not say so.

TSK-125 ran an amended copy (reference: conflict when a base entry is replaced on both sides by different new
entries, found by place; mutation: also replace an entry in place): 4 × 50,000 triples, 0 wrong or silent clean.
The page `json-triple-probes.md` is at about 560 words and its folder `testing/probes/` holds 10 items, so the
finding did not fit there within the wiki limits.

## Acceptance criteria
```gherkin
Scenario: the probe knows amendment 1
  Given the JSON random-triple probe source
  When it runs on the current main
  Then its reference treats an array entry replaced differently on both sides as a conflict, its mutations
  produce such triples, and it reports no wrong or silent clean result
```

## Out of scope
- Any change to the JSON handler.
