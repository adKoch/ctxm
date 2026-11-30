# Browser check follow-ups from 7N r1
Proposed by: inspector, task `REQ-012-7N-browser-check-nits` r1.

- Save the pipe-end probe as a case in `scripts/browser/tests/call-sites.test.mjs`: `holderHandingPipeNaming` already hands over a real pipe end; today a revert of `kill-check.mjs:110` passes every saved test.
- Give the tour's count an expectation that does not come from the list it walks: "N of N" passes for any N.
- Let `stopHeldBrowser` (`scripts/browser/lib/kill-check.mjs:82-85`) survive a holder that named a folder of the right form but sent no handle: `pipeEnd.destroy()` then throws inside `finally`, so `stopWhatIsLeft` never runs and the error replaces the check's verdict.
- Have the planner's abuse-case lines name the outcome per case instead of "each refused".
