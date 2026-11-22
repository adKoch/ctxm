# ctxm serve ends when it cannot print its address
Proposed by: foundation-worker, task REQ-012-2J-browser-pipe (2026-11-22)

Proposed: have `ctxm serve` end when it cannot print its address (a closed pipe); it would close the same window from the product's side, and cli rule 6 says a closed pipe ends a command quietly.
