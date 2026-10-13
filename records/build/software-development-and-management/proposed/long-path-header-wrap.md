---
id: TSK-nnn
title: A long project path does not make the merge-view screen scroll sideways
status: proposed
requirement: REQ-001
release: 0.1
milestone: <n>
branch:
depends_on: [TSK-020]
scope: [web/src/views/**, web/src/lib/**, web/tests/**]
wiki: []
rounds: { review: 0/3, defect: 0/3 }
found_by: [milestone 4 test (tester)]
approved_by:
---
## Goal
The conflict screen's header shows the project path unbroken, so a long path gives the whole page a horizontal
scrollbar (cosmetic, milestone 4 test observation 3). The outcome wanted: long paths wrap or truncate visibly within the
page width, still as `shown` text.
