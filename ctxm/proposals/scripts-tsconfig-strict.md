# scripts-tsconfig-strict
Proposed by: standard-worker, task `REQ-012-2H-lint-script-mjs` (submission, 2026-11-27).

Proposed: make `scripts/tsconfig.json` strict by annotating the roughly 266 untyped parameters. It would catch more,
but it touches most `.mjs` files, so it is a separate item.
