# One accessor for the shared 415 in the stub
Proposed by: inspector, task `REQ-010-7G-web-stub-warning-bar` r1.

One accessor in `ContractExamples` for a shared response (`components/responses/UnsupportedMediaType`), used by `guard.ts`, `#jsonOnly` and `project-routes.ts:51` — three places name an operation to reach the same 415.
