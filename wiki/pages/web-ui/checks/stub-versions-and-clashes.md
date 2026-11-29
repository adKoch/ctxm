---
covers: [web/stub/versions.ts, web/stub/parameters.ts, web/stub/guard.ts, web/stub/clash-cases.ts, web/stub/examples.ts]
reviewed: 2026-11-29
---
# The stub's versions, closed queries and clashes

How the contract stub answers a template at a version, a query the contract does not declare and a plan's clash warning,
as the server does (REQ-010; `stub-and-tests.md`).

- Versions: `versions.ts` releases `rust` as the contract's `several` example lists them and refuses a
  read in the server's order (`../../server/template-versions/README.md`). `parameters.ts` closes every operation's
  query as the server does: `queryRefusal` refuses an undeclared parameter, one given twice, a required one left out
  and a value outside a parameter's `enum` (the `unreadableValue` example) before the operation runs, and before
  the guard's `415` (`guard.ts`: `isJson`, shared by the body checks). `ContractExamples` offers `operations()`,
  `operationAt()` (each `ContractOperation` has an `id`) and `pattern(schema)`; the stub's own words are checked
  against the contract's examples.
- Clashes (REQ-010 d): `clash-cases.ts` answers `getIncoming` and `getDraftPreview` of `/home/me/shooter` with clash
  groups, one with a hostile name; `StubProjects.loseClashes(project)` makes a project's plans answer `unread`.
