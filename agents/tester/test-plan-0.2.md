# Test plan 0.2 (main 5a92806)

Ordered by risk. Run from `nix develop`; every run below passed at this commit except the one minor defect listed in the report.

| Run | What | Covers |
|---|---|---|
| C | `scripts/check.sh` (build with CSP check, lint, Rust unit + vectors + 48 e2e files, Vitest 232 tests, check-wiki, check-api, check-notices; 1 m 18 s) | all Vitest scenarios; 0.1 e2e |
| R | `agents/tester/run-r02.sh <scratch>`: `m1-nav` (addresses, history, reload, hostile names, token, not found), `m1-ui` (badges, conflicted first, cards, filter, shortcuts, keyboard, no Back button), `m1-look` (contrast of every text node, both themes, 1280 and 400 px, no sideways scroll), `m4-browser` (the 0.1 browser check, resolve flow) and `MORE=1` (preview, compose, hostile project), each with CSP violations reported; ~1 min | TSK-054, 055, 057..063; REQ-002 §4 |
| J, S | `tests/e2e/release/journey.sh` and `scenarios.sh` on `nix build` output | 0.1 packaged-binary journey |
| W | `wc -w` on the 14 pages of TSK-056, lines over 120 characters, rule-line count and text before and after the split, `scripts/check-wiki.sh` | TSK-056 |
| G | grep of `web/src` for stray header/nav rules, wrapping rules, colours of ErrorBox and DiffLines, history entry contents (`history.state` printed by `m1-nav`) | TSK-061, 062, 063 |

## Scope review
Deleted: `m1-explore.mjs` (a debug dump; `m1-nav` loads the same page and asserts), `csp-probe.mjs` (the bare-page CSP probe; `m1-*` and `m4-browser` report CSP violations and `Log` entries on every screen, `tests/e2e/tests/server_ui.rs` asserts the header and nonce), `run-m4-browser.sh` (replaced by `run-r02.sh`, which also runs the 0.2 drivers), `m1-extra-setup.sh`, `m1-states-setup.sh`, `m1-mixed-setup.sh` (merged into `m1-setup.sh`).
Merged: one root and one runner for the four browser drivers, run in parallel (about 1 min).
Added: `m1-ui` asserts that a conflicted file is listed first in a mixed project (TSK-059).
No Vitest or Rust test deleted: none tests behaviour the release made obsolete (the Back-button test of TSK-054's milestone was already turned into "has no Back button", `navigation.test.ts`).

## Round 2 (main 089ebd4: TSK-062 retest, 064, 065, 066)
Run C and R again, R extended with `m5-width.mjs` (1900/1280/400 px, light and dark: no sideways scroll, sidebar and breadcrumb visible, content fills the window at 1900, the file viewer wraps long lines with one number per real line, Not found with 300-character and hostile names for template, fragment, project and file, filter no-match with a long text). All passed.
