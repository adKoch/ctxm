// scripts/audit.sh end to end on stand-in tools: what it answers, and that a run that answered leaves nothing.
import assert from "node:assert/strict";
import { test } from "node:test";
import { runAudit } from "./audit-run.mjs";

test("vulnerable locks fail, each finding named with its version and advisory", () => {
  const run = runAudit();
  assert.equal(run.status, 1, run.stderr);
  assert.match(run.stdout, /^Cargo\.lock: vulnerable libz-sys 1\.1\.29 RUSTSEC-2026-0544 "heap buffer overflow"$/m);
  assert.match(run.stdout, /^web\/package-lock\.json: vulnerable happy-dom 21\.0\.1 GHSA-834v-8h66-3h79 /m);
  assert.match(run.stdout, /^Cargo\.lock: warning unsound tokio 1\.53\.2 RUSTSEC-2026-0386 /m);
  assert.match(run.stdout, /^Cargo\.lock: known vulnerabilities: 1$/m);
  assert.match(run.stderr, /^error: the locked dependencies have known vulnerabilities \(2, listed above\)/m);
  assert.deepEqual(run.runFolders, []);
});

test("locks without a known vulnerability pass after both controls, warnings printed", () => {
  const run = runAudit({ vulnerableCrates: false, vulnerableNpm: false });
  assert.equal(run.status, 0, run.stderr);
  assert.match(run.stdout, /^control: the crates data finds time 0\.1\.43 RUSTSEC-2020-0071$/m);
  assert.match(run.stdout, /^control: the npm data finds lodash 4\.17\.20 GHSA-35jh-r3h4-6jhm$/m);
  assert.match(run.stdout, /^Cargo\.lock: warning unsound tokio /m);
  assert.match(run.stdout, /^no known vulnerability in the locked dependencies$/m);
  assert.doesNotMatch(run.stdout, /^answer /m);
  assert.deepEqual(run.runFolders, []);
});
