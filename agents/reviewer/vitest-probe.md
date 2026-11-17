# Probing a web model with a throwaway Vitest file

- `npx` is not on the host; run `web/node_modules/.bin/vitest run tests/<file>.test.ts` from `web/`.
- `console.log` output does not show in the run's log; print a value through a failing `expect(value).toEqual([])`.
- Put the file in `web/tests/` (the include glob), delete it right after, and check `git status --short` is clean.
- Found with it (TSK-145): outline loop roots are walked after the other roots but re-sorted in front of them, so an
  "also under" line can be read before the full one.
