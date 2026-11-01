# Test plan 0.3 (main be47e29)

Ordered by risk. Run from `nix develop`; the browser tier runs against the packaged binary (`nix build`).

| Run | What | Covers |
|---|---|---|
| C | `scripts/check.sh` (build with CSP check, lint, Rust unit + vectors + e2e, Vitest, check-wiki, check-api, check-notices; ~1.5 min) | the Vitest and Rust scenarios of every task; TSK-068 notices, TSK-072/077/078/079 check-api and contract tests |
| B | `agents/tester/run-r03.sh <scratch> result/bin/ctxm`: `r03-m1` (Geist fonts, own origin, Markdown preview, hostile Markdown), `r03-m1-fallback` (font files blocked), `r03-m2` (drag, keyboard move, follow per source, clash, description Edit / Save / stale, hostile, 400 px dark), `r03-final` (Compose in 4 viewport/theme combinations, keyboard only from first Tab to the stored template, hostile description in Compose, file-preview headings, description headings), `m1-nav`, `m1-ui`, `m1-look`, `m4-browser` `MORE=1` | TSK-068, 071, 073, 074, 078; REQ-003 §4 look and keyboard |
| J, S | `tests/e2e/release/journey.sh` and `scenarios.sh` on the `nix build` output | packaged binary, 0.1 and 0.2 scenarios unchanged |
| P | packaged `ctxm templates` and `show` on the library the browser run composed (multi-line descriptions, mixed link and copy) | TSK-069, 070 through the CLI |
| M | binary size and THIRD-PARTY-NOTICES for Geist | TSK-068 |

## Scope review
Deleted: `a_name_with_a_git_segment_is_an_invalid_name_on_a_read_or_preview_as_on_a_save` (`tests/e2e/tests/server_description.rs`): `m2_scenarios_03.rs::git_names_are_invalid_on_every_template_operation` asserts the same on `/templates/detail` and `/templates/preview` for more names (`a/.git`, `.GIT/x`, `../x`, `x/.Git/y`, `.git`), and also compose and the description save, with a snapshot of the library.
Merged: one runner `run-r03.sh` with one root per driver, all drivers in parallel (about 1 min); `CONTRAST` moved into `m1-lib.mjs` and shared by `m1-look.mjs` and `r03-final.mjs`.
Fixed: `m4-browser.mjs` `MORE=1` composes with the Follow toggles (the radios are gone).
Kept: `r03-m2-stub.mjs` (the dev server with the stub, a different target from the packaged server), `join_mixed.rs` (library level) beside `server_compose_follow.rs` and `m2_scenarios_03.rs` (HTTP): different layers.
