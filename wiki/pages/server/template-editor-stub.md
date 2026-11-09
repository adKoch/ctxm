---
covers: [web/stub/authoring.ts, web/stub/author-checks.ts, web/stub/author-request.ts]
reviewed: 2026-11-09
---
# The template editor on the contract stub

The stub answers the editor's four operations (`template-editor-api.md`) on its own library, repeating the server's
order of refusals only in part.

`web/stub/authoring.ts` answers the four; `author-checks.ts` refuses in the server's order and `author-request.ts`
reads the body as the server does. An invalid variable name is the core's `422 library-error` (TSK-096; rule:
`../web-ui/template-editor/sending.md`).
- **Not repeated:** `fragment-exists`, `overlapping-fragments` and `shared-fragment`. A directory fragment is marked
  with none.
- **Merge type:** the stub does not refuse a merge type its target's format cannot use (`append` on `CLAUDE.md`).
  The server does, at a check, a create and a save (`422 library-error`, TSK-101;
  `../core/formats/merge-types.md`). The head comment of `author-checks.ts` names it among the checks not repeated
  (TSK-103); the stub refuses only unknown merge type names, those not in its exported `MERGE_TYPES` (the
  contract's `MergeType`, `json-merge` and `json-override` included since TSK-108; a test pins the two equal:
  `api-contract.md`). TSK-102 (copying the rule into the stub) was canceled.
- A save moves the stub's commit; written content is kept in `StubLibrary.written` and read back by `getFragment`
  and the editor's read. A check works the save out alike and marks the draft's written files from the draft itself,
  storing nothing.
