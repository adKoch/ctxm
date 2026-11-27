---
covers: [scripts/lib/script-checks.sh, scripts/biome.json, scripts/tsconfig.json, scripts/tsconfig.in-page.json, scripts/lint.sh, scripts/format.sh]
reviewed: 2026-11-27
---
# Lint and format of the scripts' own files

How `scripts/lint.sh` and `scripts/format.sh` check `scripts/` itself, beside the web UI's tools (`README.md`).

`scripts/lint.sh` and `scripts/format.sh` also check `scripts/` (`scripts/lib/script-checks.sh`, which uses `web.sh`'s packages, so it runs when `web/package.json` exists): shellcheck on the shell scripts and the bash stand-ins; Biome (`scripts/biome.json`) and `tsc` on the `.mjs` files and the Node stand-ins, with `scripts/tsconfig.json` (strict but `noImplicitAny`) and `scripts/tsconfig.in-page.json` (DOM types, `look.mjs` only: its code runs in the page). A stand-in has no extension, so each Node one is checked as a copy with `.mjs` added under `.cache/script-standins/<step>-<random>/`, removed when the run ends. A stand-in of an unknown interpreter and a folder under `scripts/` the run cannot read are refused, never skipped. A saved test that runs a library function in a scratch copy links `web/node_modules` into it (`default-shell-copy.mjs` is the example).
