# sourced-scripts-risk-mark
Proposed by: release-tester, task `AD-REQ-009-T-B` (observation), for ctxm's code-running marks.

"The apply plan marks only collect-metrics.sh as "can run code". The sourced `metrics/*.sh` files are not marked, because they have no shebang. This is for main to judge."

Main: network-security rule 10 names scripts as code-running whatever their shebang; a sourced `.sh` (and `.jq` read by
a script) can run code. A change to ctxm's risk marks (`apply::risks_of`) is new behaviour: outside every 0.8 set.
