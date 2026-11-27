# setup-setpriv-sentence
Proposed by: inspector, task `v0.8-W2-docs-followups` (round 2, on 4d735c5c). Placed: W3.

1. `docs/setup.md`, lines 25-27 (nit). The rewrap makes the `setpriv` half one long chain that is hard to parse: "`setpriv` by the browser check (…), which starts the browser and `ctxm serve` by it, so they end with the check, and refuses any other path, and by that check's guard tests in `scripts/test.sh` (…)". The last "and by …" belongs to "`setpriv` by". But it follows "refuses any other path" directly, so it reads as if it continued that clause. A semicolon before it, or putting the guard tests first, would make it clear. The facts are right.
