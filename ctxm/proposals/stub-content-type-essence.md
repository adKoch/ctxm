# stub-content-type-essence

Proposed by: inspector, task REQ-010-4Kb-server-followups (inspection r1).

Proposed: one content-type test for the stub (`guard.ts` and `#jsonOnly`) that follows the guard's essence comparison — two places hold the looser `startsWith` rule.
Also: Proposed: make the stub's 415 cover any method and path with a non-JSON body, as the guard does (rest of finding 10, proposal `stub-content-type-essence`). Why: the essence part is done, but `unsupportedBody` is still POST-only on known operations.
