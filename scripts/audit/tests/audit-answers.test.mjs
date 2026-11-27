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

test("catches: the printed date is the day flake.lock records, not the newest advisory's own in each database", () => {
  const run = runAudit({ vulnerableCrates: false, vulnerableNpm: false });
  assert.equal(run.status, 0, run.stderr);
  assert.match(
    run.stdout,
    /^advisory data: crates 2026-11-19 \(RustSec\), npm 2026-11-20 \(GitHub\): the newest advisory's date in each$/m,
  );
  assert.doesNotMatch(run.stdout, /without a usable date/);
});

test("catches: a record dated far in the future, or malformed, becomes the printed date unseen", () => {
  const future = {
    crate: "tokio",
    version: "9.9.9",
    id: "RUSTSEC-2999-0001",
    kind: "unsound",
    title: "t",
    date: "2999-01-01",
  };
  const malformed = {
    name: "svelte",
    version: "9.9.9",
    id: "GHSA-aaaa-bbbb-cccc",
    summary: "s",
    modified: "9999\u001b[2J",
  };
  const run = runAudit({
    vulnerableCrates: false,
    vulnerableNpm: false,
    moreCrateAdvisories: [future],
    moreNpmAdvisories: [malformed],
  });
  assert.equal(run.status, 0, run.stderr);
  assert.match(run.stdout, /^advisory data: crates 2026-11-19 \(RustSec\), npm 2026-11-20 \(GitHub\): /m);
  assert.match(
    run.stdout,
    /^advisory data: crates advisories without a usable date, never taken as the newest: 1; the first is RUSTSEC-2999-0001\.md 2999-01-01$/m,
  );
  assert.match(
    run.stdout,
    /^advisory data: npm records without a usable date, never taken as the newest: 1; the first is GHSA-aaaa-bbbb-cccc\.json "9999\\u\{1b\}\[2J"$/m,
  );
});

test("catches: the audit writes outside .cache/: beside a lock, in the caller's home, in the list", () => {
  assert.deepEqual(runAudit().writtenOutsideCache, []);
  assert.deepEqual(runAudit({ vulnerableCrates: false, vulnerableNpm: false }).writtenOutsideCache, []);
  assert.deepEqual(runAudit({ dataWithoutControl: "npm" }).writtenOutsideCache, []);
});
