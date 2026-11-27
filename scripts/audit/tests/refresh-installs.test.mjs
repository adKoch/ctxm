// scripts/update-advisories.sh when it reaches the upstreams: it installs the lock pinning their newest commits, and
// only after the audit's controls passed on the new data with the new shell's tools; or it changes nothing.
import assert from "node:assert/strict";
import { test } from "node:test";
import { PINNED, runRefresh } from "./refresh-run.mjs";

const NEWER = { rustsec: "c".repeat(40), github: "d".repeat(40) };
const INSTALLED = /^flake\.lock pins the new data;/m;

test("a refresh that reaches the upstream installs the lock pinning its newest commits", () => {
  const run = runRefresh({ upstream: NEWER, resolved: NEWER });
  assert.equal(run.status, 0, run.stderr);
  assert.match(run.stdout, INSTALLED);
  assert.match(run.stdout, /^after: {2}crates 2026-11-21, 2 advisories \(RustSec\); npm 2026-11-22, 3 records/m);
  assert.match(run.lock, new RegExp(NEWER.rustsec));
  assert.match(run.lock, new RegExp(NEWER.github));
});

test("a refresh that reaches the upstream and finds the pinned commits newest changes nothing", () => {
  const run = runRefresh({ upstream: PINNED });
  assert.equal(run.status, 0, run.stderr);
  assert.match(run.stdout, /^the advisory data is already the newest; flake\.lock is unchanged$/m);
  assert.match(run.lock, new RegExp(PINNED.rustsec));
});

// catches: a refresh installs new data before both controls ran on it, or its controls start the tools by name,
// which the default shell, where the refresh runs, does not have on PATH.
test("a refresh runs both controls on the new data before it installs it", () => {
  const run = runRefresh({ upstream: NEWER, resolved: NEWER });
  assert.equal(run.status, 0, run.stderr);
  const order = [
    "after: ",
    "control: the crates data finds time 0.1.43 RUSTSEC-2020-0071",
    "control: the npm data finds lodash 4.17.20 GHSA-35jh-r3h4-6jhm",
    "flake.lock pins the new data;",
  ];
  const found = order.map((start) => run.stdout.split("\n").findIndex((line) => line.startsWith(start)));
  assert.deepEqual(
    found,
    [...found].sort((a, b) => a - b),
    run.stdout,
  );
  assert.ok(!found.includes(-1), run.stdout);
});

// catches: a successful refresh leaves a file beside flake.lock (a staged lock, a tool's report, a git home).
test("a refresh that installs changes flake.lock and nothing else outside .cache/", () => {
  const run = runRefresh({ upstream: NEWER, resolved: NEWER });
  assert.equal(run.status, 0, run.stderr);
  assert.deepEqual(run.writtenOutsideCache, ["repo/flake.lock"]);
  assert.deepEqual(run.runFolders, []);
});

// catches: the refresh's controls start the tools of the shell of the data pinned now (its values read in place of
// the new shell's), so the new data is checked by tools it was never built with.
test("a refresh's controls start the new shell's cargo-audit and osv-scanner, and no other", () => {
  const run = runRefresh({ upstream: NEWER, resolved: NEWER });
  assert.equal(run.status, 0, run.stderr);
  assert.deepEqual(run.toolsRun, ["new cargo-audit", "new osv-scanner"]);
});
