---
covers: [web/tests/**, web/vitest.config.ts]
reviewed: 2026-11-17
---
# Probing a web model with a throwaway Vitest file

How to try a case against a model or component without keeping a test (TSK-145); the reviewer's longer recipe from a
copy of `web/` is in `ui-testing.md`.

- `npx` is not on the host: from `web/` run `node_modules/.bin/vitest run tests/<file>.test.ts` (the folder exists
  once `scripts/test.sh` has linked it; never `npm ci`, `../../development/working-in-worktrees.md`).
- `console.log` output does not show in the run's log: print a value through a failing
  `expect(value).toEqual([])`.
- Put the file in `web/tests/` (the include glob), delete it right after, and check `git status --short` is clean.
- Found this way: the outline's loop roots were walked after the other roots but sorted in front of them, so a
  shortened second line could come before the full one (TSK-145; since TSK-149 every place holds the whole branch,
  `../lineage/outline/shape.md`).
