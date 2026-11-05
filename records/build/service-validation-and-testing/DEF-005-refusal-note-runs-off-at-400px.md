---
id: DEF-005
title: The template editor's "Saving now would be refused" line does not wrap a long name at 400 px
status: closed
task: TSK-104
found_by: final testing 0.4 (tester), 2026-11-05
severity: minor
release: 0.4
---
## Incident (ISO/IEC/IEEE 29119-3)
Defect: new, found by `m2-flow5.mjs`
Scenario violated: TSK-085 "narrow, dark, keyboard, hostile": everything readable at 400 px (REQ-004 §4)
Steps:
1. Open a packaged `ctxm serve` at 400 px, light or dark.
2. Open #/new-template and give it a name of "wide-" plus 70 `L`.
3. Add a variable named "bad-name" plus 60 `x` (invalid).
4. Look at the line above Save.
Expected: "Saving now would be refused: library-error template `wide-LLL…`: variable `bad-name…` is refused…" wraps inside the window.
Actual: the span.message in TemplateForm.svelte:168 does not wrap an unbroken long name. Its line boxes run to x=641 and 583 in a 400 px window (client rects [16,641], [16,583]), so the text is cut off at the right edge. `scrollWidth` does not exceed the window, so only the per-element check "O: no sideways scroll 400" catches it, and it does (light and dark).
Severity: minor
Evidence: `m2-flow5.mjs` outputs "FAIL O: no sideways scroll 400 light/dark", with `wide: ["SPAN.message"]`. Screenshot `edit-400-light.png` showed the same.

## Log
- 2026-11-05: filed by the Leader from the 0.4 final testing report (tester, main 1238aca; test branch merged), verbatim. Fix task TSK-104, defect round 1/3.
- 2026-11-05: fixed by TSK-104 (merged after review PASS); retest at the final testing round 2.
- 2026-11-05: retest at the 0.4 final testing round 2 (1e9f2bd) passed ("O: no sideways scroll" at 400/1280/1900 px, light and dark). Closed.
