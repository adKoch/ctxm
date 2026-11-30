# 7N r2 nits and Docs lines
Proposed by: inspector, task `REQ-012-7N-browser-check-nits` r2 (0 blocking).

Main: the wiki files outside the item's four (two new pages, three edited) are accepted — the split rule required them. The Docs lines go to the librarian's maintenance batch.
- `wiki/pages/web-ui/checks/browser-check.md:24-25`: "what else the start gives and checks" — the listener check stayed in `boundary.md`
- `wiki/pages/security/trust-boundaries.md:22`: cites `boundary.md` for the profile and flake path facts, now in `browser-start.md`
- `boundary.md:36-37` and `screens-tour/README.md:29`: round-1 trims the pages no longer need
- `boundary.md:38-39`: subject of "removes"
- `scripts/browser/lib/guards.mjs:5`: header misses `refuseDetachedChild` (its case is in `children.test.mjs`)
- `browser-drivers/README.md:3`: `reviewed:` not moved
- `wiki/archive.md`: no rows for the two section moves
