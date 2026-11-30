---
covers: [scripts/browser/drivers/addresses.mjs, scripts/browser/drivers/look.mjs, scripts/browser/drivers/keyboard.mjs]
reviewed: 2026-11-30
---
# Seeded breaks the tour drivers failed on

The breaks seeded into the page to show that `addresses`, `look` and `keyboard` fail when the page breaks what they
check; what they check is in `README.md`.

## 2026-11-27, the tour of 14 screens (it has 18 since 2026-11-29)
Each break was a script injected into every document of the tab (`Page.addScriptToEvaluateOnNewDocument`):
- a reload that replaced the address with `#/library`: `addresses` failed 13 reloads and every step back and
  forward (39 verdicts, in 39 s);
- `h2 { color: #aaa }`: `look` failed the 28 light-scheme screens;
- a title 520 px wide below 400 px: `look` failed the 28 phone screens (`main 524 > 336`);
- `:focus-visible { outline: none }`: `keyboard` failed all 14 screens.
