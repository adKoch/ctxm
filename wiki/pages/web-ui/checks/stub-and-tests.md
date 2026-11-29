---
covers: [web/stub/**]
reviewed: 2026-11-29
---
# The web UI's contract stub

The stub answers as the server does, from the examples in `docs/api/openapi.yaml`; tests and the Vite dev server use it.
How the UI is tested: `ui-testing.md`.

The layout is in `../screens/structure/README.md`.

## The stub
`stub/examples.ts` reads `docs/api/openapi.yaml` and returns its examples by operation and status, so a changed
example changes the tests. `stub/contract.ts` routes and refuses as the server would (401 without a 64-hex Bearer
token, compose refusals in the core's order, unknown body fields `bad-request`). The library side: `library.ts`
(templates, composed ones, the description save), `stub-templates.ts` (made-up ones, the Markdown samples),
`compose-clash.ts`, `template-names.ts` (the server's name rules). The project side: `project-routes.ts` (routes,
closed bodies), `projects.ts` (the operations in the server's order: registry, denylist, lock, flag),
`project-cases.ts` (the example projects, a hostile one), `draft-cases.ts` (`/home/me/shooter`: several templates,
own files, the only draft; `../screens/views/draft.md`), `resolution.ts` (review, markers, plan identifier, diff
lines). Tests use `stub.projects.editOnDisk` (then `plan-changed`) and `failNextWrite` (a refusal). The template
`markdown` holds the Markdown samples of `examples.ts` (`MARKDOWN_FILE`, `HOSTILE_MARKDOWN`, TSK-071); other file
fragments hold `HOSTILE_CONTENT`. `stubServing` (`markdown-preview.test.ts`) puts a sample into `rust/CLAUDE.md`.
- Compose (TSK-072): a followed source is a `link` item, a copied one's items are copied. A copied and a followed
  source refuse as the core does (`variable-clash`, then `entry-clash` on one fragment and target of their previews).
  Every made-up template holds `hooks/check.sh` for `.claude/hooks/check.sh`, so two always clash.
  `rust` previews as the contract example, so a followed `rust` and copied made-up ones never clash.
The stub of the template versions, the closed queries and the plan clashes: `stub-versions-and-clashes.md`.
- Lineage (TSK-132): `lineage.ts` walks it as the core does for every template the stub holds (examples, composed,
  authored; `rust` lists only `claude-base`, unlike the contract's example), so a chain built through the API answers
  direct, indirect and forked; `stub.library.deleteOnDisk(name)` drops a template as `rm -r` would, so a template
  linking it links a missing one (TSK-138; saves refuse a missing link); a made-up template keeps the lineage it was
  listed with, and its `forkedFrom` is read from it (`game\u{a0}art` forked from the missing `art`).
- A description save refuses in the server's order (a malformed name, `readAt`, an unknown template) and moves
  the commit (then the old one is `library-changed`); compose does not.
- A read or preview of a `.git` name is `invalid-name` (TSK-078); that rule only, so hostile names stay readable.
- The template editor (TSK-084): `authoring.ts` reads any stub template for editing (made-up ones: a file, a
  withheld `.env`, the executable `hooks/check.sh` marked `executable` and `script`, the `skills/review` folder),
  creates and saves in the server's order of refusals (`author-checks.ts`), and moves the commit; what it does not
  repeat, and that it refuses no unsupported merge type: `../../server/template-editor/stub.md`.
  `checkTemplate` (TSK-093) refuses as the save named by `save` does
  and answers what it would store, leaving the commit. An invalid variable name (`1st`, `project`) is the server's
  `422 library-error` (TSK-096), its reason from the page's `nameProblem` (`variables.ts`, the core's rule and words)
  and the name through `shownOf` (TSK-097). `client.test.ts` tests the client itself and the library writes;
  `client-authoring.test.ts` the template editor's read, saves and check (TSK-095). Both get their client from
  `helpers.ts` `recordingClient` (the stub behind a client that records each fetch), which `reloadApp` uses too.
- The stub follows the server's guard and queries where tests pin it (`stub-follows-server.test.ts`): a body that is
  not JSON is 415 on any method and path; a parameter's `enum` is read inline or behind a `$ref`; a `save` word the
  stub has no checks for is refused. `shownOf` follows the core's `escaped` over `tests/shared/escaped-vector.tsv`
  (`escaped-vector.test.ts`; the core's side is `crates/core/src/library/tests/escaped_vector.rs`): where they differ the
  stub follows the core (a NUL prints `\0`, a combining mark and an unassigned code point as `\u{..}`).
