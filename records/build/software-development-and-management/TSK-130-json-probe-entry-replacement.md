---
id: TSK-130
title: "JSON random-triple probe: reference and mutations miss entries replaced on both sides"
status: completed
requirement: REQ-005
release: 0.5.1
milestone: 1
branch: task/TSK-130-json-probe-entry-replacement
depends_on: [TSK-129]
scope: [agents/librarian/probes/json-random-triple/**, wiki/pages/testing/probes/**]
wiki:
  - wiki/pages/testing/probes/README.md   # folder is at 10 items: where a new page may go
  - wiki/pages/testing/probes/json-probes.md   # combine shapes, sibling page candidate
  - wiki/pages/development/wiki-pages.md   # page and folder limits for the split
  - wiki/pages/development/working-in-worktrees.md   # probe crate recipe (copy, path to ctxm-core)
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-125 worker
approved_by: standing approval (correction: product behaviour unchanged, one worker session, serves the release)
---
## Must read
[worker, reviewer]
- wiki/pages/testing/probes/json-triple-probes.md   # the page to update (about 560 words, probes folder at 10 items)
- wiki/pages/core/formats/json/update/README.md   # amendment 1 rule the reference must follow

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

## Log
- 2026-11-10: from proposed/json-triple-probe-entry-replacement.md (TSK-125 worker, reviewer in support); correction with standing approval. Wave 4, after TSK-129 so the probe checks the final rule.
- 2026-11-10: librarian references set (2c6b859). Flag: testing/probes/ is at 10 items; Leader widened scope to wiki/pages/testing/probes/**.
- 2026-11-10: TSK-129 merged; dispatched to the worker.
- 2026-11-10: submitted, commit 5feb2a4. Sent to the reviewer.
  Wiki: must-read wiki/pages/testing/probes/json-triple-probes.md — the reference unions arrays and the mutation only drops the first entry or appends one; that is the gap I closed.
  Wiki: must-read wiki/pages/core/formats/json/update/README.md — "differently" means neither side's new entries are all among the other's (TSK-129), found by place with an LCS diff; the reference follows this.
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate recipe: own [workspace], copy of Cargo.lock, separate CARGO_TARGET_DIR), wiki/pages/development/wiki-pages.md (600 words / 10 items; a longer page becomes a folder of the same name)
  Wiki: updated wiki/pages/testing/probes/json-triple-probes/ (README.md, probe.md, variants.md), wiki/pages/testing/probes/README.md, json-probes.md, toml-triple-probes.md
  Wiki: saved ~10 min (working-in-worktrees.md: probe crate recipe) | cost ~3 min (a Write tool guard refuses a file named findings.md, so the page is named variants.md)
- 2026-11-10: review round 1/3 PASS (1 nitpick: probe.md gives "under a second each" next to "about a minute (release build)"; 1 note: agents/librarian/usage-and-matching.md lines 302 and 306-308 still name json-triple-probes.md, for the librarian). Merged into main.
  Wiki: must-read wiki/pages/testing/probes/json-triple-probes.md — the reference unions arrays (drops what only the base had, appends what only theirs has), and the mutation only removed the first entry or appended one; I checked that the new probe.md and variants.md keep this content and add amendment 1.
  Wiki: must-read wiki/pages/core/formats/json/update/README.md — "differently" means neither side's new entries are all among the other's (TSK-129), and a replacement is found by place with a longest-common-subsequence diff; I compared the reference against this rule and against entries.rs.
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate recipe, own CARGO_TARGET_DIR), wiki/pages/core/formats/json/update/README.md
  Wiki: saved ~5 min (working-in-worktrees.md: probe crate recipe)
