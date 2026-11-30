# The ctxm guard lets .. paths through
Proposed by: standard-worker, task `AD-REQ-009-F2-library-check-tidy`.

The guard allows `..` paths. `sub/../managed.md` and `a/../.ctxm/x` are not refused, because the guard compares the raw string with the managed list and the `.ctxm/` prefix. This is the same before and after my change, and I kept it exactly. I did not fix it. Normalising the path before matching would be a behaviour change to a boundary hook, so it is a separate owner decision (network-security rule 4).

Also: the guard's `sed` fallback when jq is missing is also a trust-boundary parser. A test for it is worth adding when the `..` question is settled.

Main: a gap in a boundary hook (an agent can edit a managed file or `.ctxm/` through a `..` path without the guard refusing); in every project with the ctxm template, in 0.8.0 too. For the owner, raised at once.
