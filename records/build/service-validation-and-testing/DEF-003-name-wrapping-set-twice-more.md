---
id: DEF-003
title: Name wrapping is written again in ComposeScreen and NoMatch
status: closed
task: TSK-062
found_by: final testing 0.2 (tester), 2026-10-31
severity: minor
release: 0.2
---
## Incident (ISO/IEC/IEEE 29119-3)
Defect: TSK-062
Scenario violated: one place says how names and long titles wrap ("each is set once")
Steps: grep `overflow-wrap` and `white-space: pre-wrap` in web/src. look.md "Where a name wraps" says a name in a body is wrapped only by `Shown`'s `wrap` prop and is "set once each, never per screen".
Expected: a typed or shown name wraps through that one rule.
Actual: the same two declarations (`white-space: pre-wrap; overflow-wrap: anywhere`) are written again as `.typed` in two components. They are in web/src/views/ComposeScreen.svelte:178 and web/src/lib/shell/NoMatch.svelte:26. They repeat `Shown`'s `.anywhere` (web/src/lib/Shown.svelte). The ComposeScreen comment even says "wraps as a shown one does (Shown, wrap="anywhere")". A later change to name wrapping would miss both copies. Visible behaviour is unchanged: the 400 px runs show no sideways scroll on any screen, including the hostile ones.
Severity: minor
Evidence: grep output; `m1-look` shows no overflow at 400 px.

## Log
- 2026-10-31: filed by the Leader from the 0.2 final testing report (tester, main 5a92806; test branch merged b0ac8bd), verbatim. Fix task TSK-064, defect round 1/3. NoMatch.svelte (lib/shell/) was outside TSK-062's scope, so the fix task's scope adds it.
- 2026-10-31: fixed by TSK-064 (merged after 2 review rounds); retest at the second final test.
- 2026-10-31: retest at the 0.2 final testing round 2 (089ebd4) passed (one wrapping rule for names; no sideways scroll at 1280/400 px, both themes). Closed.
