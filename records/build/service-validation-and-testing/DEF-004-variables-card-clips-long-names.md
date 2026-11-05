---
id: DEF-004
title: The Variables card clips a long variable name and squeezes its default at 400 px
status: closed
task: TSK-099
found_by: milestone 2 test 0.4 (tester), 2026-11-05
severity: minor
release: 0.4
---
## Incident (ISO/IEC/IEEE 29119-3)
Defect: TSK-085 (template editor, owner view) / TSK-086 (variables)
Scenario violated: "narrow, dark, keyboard, hostile" (TSK-085) and "narrow, dark, keyboard" (TSK-086). Everything must be readable at 400 px, and the editor now lets a user store long variable names.
Steps: on a packaged `ctxm serve` (nix build of ce69dd4), set the window to 400 px wide. New template, add a variable named `v1_` followed by 60 `n`, with a default of 80 `d`, then Save. The template screen opens. Scroll to the Variables card. Light and dark both show it.
Expected: the name and default wrap and are readable, with no sideways clipping (REQ-004 §4, 400 px).
Actual: the name is cut off at the right edge, and the default is squeezed into a column about 0 px wide. The card grows to about 5400 px tall and is mostly empty (page height 5693 px). The cause is `dl.variables { grid-template-columns: max-content 1fr }` in `/home/adam/projects/context-manager/web/src/app.css`:135. A long name takes `max-content`, which leaves the `1fr` default column nothing. The same CSS is used by PreviewScreen's variables. The CSS itself predates this milestone; the editor makes it easy to create such names.
Severity: minor
Evidence: `/tmp/claude-1000/-home-adam-projects-context-manager/d04239d1-977a-45ab-a98a-561e9777e26c/scratchpad/shots/screen-400-dark.png` and `.../shots/vars.png`. Produced by `m2-flow5.mjs`, where the checks "O: template screen no sideways scroll" pass because the clipping is inside the card, so scrollWidth is not exceeded.

## Log
- 2026-11-05: filed by the Leader from the 0.4 milestone 2 test report (tester, main ce69dd4; drivers merged from test/0.4-m2 f5d978d), verbatim. Fix task TSK-099, defect round 1/3. web/src/app.css was outside TSK-085's and TSK-086's scope, so the fix task's scope adds it.
- 2026-11-05: fixed by TSK-099 (merged after review PASS); retest at the final test.
- 2026-11-05: retest at the 0.4 final testing (1238aca) passed (dl.variables at 400/1280/1900 px, light and dark; page 2078 px tall at 400 px). Closed.
