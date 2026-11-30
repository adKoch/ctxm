---
covers: [scripts/browser/fixtures/**, scripts/browser/tests/fixtures.test.mjs]
reviewed: 2026-11-30
---
# Fixtures of the browser drivers

What a driver's fixtures may do to the root they build on, and what each must do first; adding a driver: `extending.md`,
the rules the guards keep: `boundary.md`.

## What a fixture needs
- The first fixture of a driver is `emptyLibrary`. `Root.git` (so `commit` and `release`) refuses, running nothing,
  until the root has a library repository of its own, so a driver that forgot it cannot commit into this checkout.
- `apply` and `update` refuse a template never released, so a fixture releases each template (`root.release`) after its
  commit and before a project applies it.
- A project is registered by its first `apply`. `ctxm draft add` on a new folder gives a draft the web UI shows as
  "No project … is registered", so a draft screen is reached from an applied project (`fixtures/clashes.mjs`).

## What a fixture may write or delete
- It writes and deletes inside its own root: the home, the library, the registry and the projects (`conflicts.mjs`
  removes `<root>/gone`).
- The one deletion of a path it did not write itself is a file git names in the root's library (a release's tree, in
  `clashes.mjs`), through `fixtures/library-file.mjs`: refused unless the path, resolved through any link, is a file
  strictly under the library (`refuseDeletionUnlessLibraryFile`, a pure guard of `lib/guards.mjs`; the fixture
  resolves the links). It takes the root's `lib` to be a real folder, not a link. A link inside the library to a file
  inside it is not refused: the file it points to is deleted and the link stays (a saved case pins it).
- `Root.environment()` sets `GIT_CEILING_DIRECTORIES` to the root, so git, `ctxm serve` included, never looks for a
  repository above it, whatever folder it runs in.
- A guard's `Refusal` in a fixture ends the whole check with the driver named (`driver-run.mjs`), not only that driver:
  one `error:` line, no summary, no verdict from the other drivers.
- The abuse cases of these guards: `scripts/browser/tests/fixtures.test.mjs`.
