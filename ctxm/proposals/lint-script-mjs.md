# Proposal: lint, format and type checks for scripts/**/*.mjs
From: inspector, task REQ-012-1C-audit-script round 1 (2026-11-21).

Proposed: lint, format check and type check for `scripts/**/*.mjs`. Why: `scripts/audit/` and `scripts/notices/render.mjs` are covered by no step of `scripts/lint.sh` (finding 8).

Also (1D worker): add `scripts/browser/**/*.mjs` to `scripts/lint.sh` and `scripts/format.sh` (Biome with the web config), and widen shellcheck's glob to sub-folders.
