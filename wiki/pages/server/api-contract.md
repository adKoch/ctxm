---
covers: [docs/api/**]
reviewed: 2026-11-30
---
# The API contract

`docs/api/openapi.yaml` is the contract, and this page says how its shape, text kinds and checks keep it in step with
the code. The core pieces and writes behind it: `api-writes.md`.

Written in TSK-017 (REQ-001 §4.8, §6; ADR-008, ADR-014), before the server and the UI.
The contract is `docs/api/openapi.yaml`; the table of operations, needs, core functions and CLI commands is in
`docs/api/README.md`. This page says how to keep the contract and the code in step.

## Shape
- OpenAPI 3.1, base `/api/v1`. Names and paths travel in query parameters (`name`, `path`, `project`, `file`), raw:
  names and paths may hold `/`. Each operation's query is closed (`local-security/guard.md`).
- Each operation names its core function and the CLI command it mirrors. The server is an
  adapter like the CLI (`../architecture/ports-and-adapters.md`): it opens `GitLibrary` and `ProjectDir` and calls
  the same core functions, so the UI and the CLI cannot disagree.
- A template name is checked with `check_storable` on every template operation except compose, which checks in the
  core (one server function, TSK-079: `local-server.md`): `../x` or `a/.git` is `400 invalid-name`, never 404.
- Classifying fields are the porcelain's fixed words (`../cli/output-and-exit-codes/porcelain.md`): file states, change
  kinds, merge types, marks, warnings. A new word in the core needs one in `openapi.yaml`'s enum too, as it needs one in
  `docs/cli.md`. A new merge type or warning word also goes into the client's `MergeType` or `Warning`
  (`web/src/lib/api/`), the editor's `MERGE_TYPES` (`draft.ts`) and the stub's (`author-checks.ts`);
  `web/tests/template-editor-json.test.ts` fails until all of them equal the contract's enum (TSK-108). The contract
  tests' `words.rs`
  compares each list across the core, the contract and the web types (`../architecture/shared-words/adding.md`); the
  change words of `ReviewedFile`, `PreviewedFile` and `ResolutionReview` are enums written in place there.
- A field added to an answer is listed in the schema's `required` too (the contract tests treat objects as closed)
  and moves the minor version in `info.version`, its `summary` and `docs/api/README.md`'s title (0.5.0, TSK-131:
  `lineage` on `listTemplates` and `getTemplate`).
- `cli` on project responses gives the exit code the matching command would give, with the meanings `success`,
  `error`, `conflicts-left`, `aborted` (`../cli/output-and-exit-codes/README.md`).
- `listTemplates` answers sorted by raw name (Rust `String` order, `list_templates` in `library-git`); the stub does
  not, so a UI that shows an order sorts itself (`../web-ui/lineage/sorting.md`).

## Text
Three kinds, each field's schema says which (ADR-014 §4):
- `Label { raw, shown }` for names, paths, sources, descriptions, variables: `shown` is `library::escaped`, the
  only form the UI displays; `raw` goes back in requests.
- `Content { encoding: utf-8 | base64, text }`: raw bytes for the editor.
- `DiffLine`: exactly the CLI's `local_diff` lines (escaped). Error `message`s are the core's `Display`, escaped.

## Checking
`scripts/check-api.sh` (in `scripts/check.sh`) runs vacuum (`pkgs.vacuum-go`) with `docs/api/ruleset.yaml`: OpenAPI
3.x schema, examples against their schemas, unique `operationId`s, no unused component; any warning fails, no
remote reference is fetched. vacuum also accepts Swagger 2.0, so the script requires `openapi: 3.x`.
- To see it fail, give it a broken copy (a path): rename `paths:`, point a `$ref` nowhere, put a string in an
  integer example; it exits 1.
- Every core function named must exist: grep `fn <name>` in `crates/` outside tests.
- The server's replies are checked against this document by its contract tests (`server-tests.md`): a
  changed schema or a new error word fails them until the server follows, and a keyword or pattern the checker does
  not know fails them loudly (`crates/server/tests/contract/schema.rs` then needs it).
- A plain scalar holding `: ` is a YAML error; quote it (`description: Core: ...`).
- A mismatched example is only a vacuum warning, hence `--fail-severity warn`.
