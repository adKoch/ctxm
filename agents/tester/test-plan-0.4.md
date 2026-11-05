# Test plan 0.4 (main 1238aca)

Ordered by risk. Browser tier against the packaged binary (`nix build`), in `nix develop`.

| Run | What | Covers |
|---|---|---|
| C | `scripts/check.sh` (~2.5 min) | every Rust, vector and Vitest scenario of TSK-081..101 |
| B | `agents/tester/run-r04.sh <scratch> result/bin/ctxm`: the 0.3 set (0.2 drivers included) via `run-r03.sh`, plus `m2-flow1..5` (create, stale, leave question, hostile, 400/1280/1900 light and dark, keyboard only, DEF-004 variables card) on fresh roots; about 1 min | REQ-004 §2-§4, TSK-085..088, 095..099 |
| J, S | `tests/e2e/release/journey.sh`, `scenarios.sh` on the `nix build` output | packaged binary, `template new/add` scenarios |

## Scope review
Deleted: none. 0.4 made no test redundant: the new Rust files (`cli_template*.rs`, `library_author.rs`, `server_author_guards.rs`) sit at different layers (CLI, library, HTTP guards) from the older ones; `library_author.rs` and `cli_template.rs` both store one template but through different entry points.
Fixed (drivers stale against 0.4): the 0.2/0.3 drivers navigated away from screens with typed text, which now ask (REQ-004 §2.4) and in headless Chrome raise a beforeunload dialog; they hung for 8 minutes. `m1-lib.mjs` and `m4-browser.mjs` accept dialogs, and `open`/`clickText` answer the in-app question "Leave without saving". `m2-flow5.mjs`: the Write/Preview check was order-dependent (the buttons sit above the content); it now uses Shift+Tab. New: the DEF-004 check (no clipped cell, no narrow cell, bounded page height) at 3 widths x 2 themes; `run-r04.sh` (one runner, fresh root per driver).
