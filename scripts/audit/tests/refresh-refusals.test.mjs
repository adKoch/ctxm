// scripts/update-advisories.sh's refusals: a refresh that did not reach the upstream reports no data and leaves
// flake.lock as it was. Nix itself answers from its cache then (a warning, exit 0), so each case is set up so that
// without its refusal the refresh would install the lock nix wrote and say it pins the new data.
import assert from "node:assert/strict";
import { test } from "node:test";
import { PINNED, runRefresh } from "./refresh-run.mjs";

const NEWER = { rustsec: "c".repeat(40), github: "d".repeat(40) };
const NEWEST = { rustsec: "e".repeat(40), github: "f".repeat(40) };
const INSTALLED = /^flake\.lock pins the new data;/m;

/** A refusal: exit 1, one `error:` line matching the reason, no data reported, flake.lock unchanged. */
function assertRefused(run, reason) {
  assert.equal(run.status, 1, run.stdout);
  assert.match(run.stderr, reason);
  assert.equal(run.stderr.trim().split("\n").length, 1, run.stderr);
  assert.doesNotMatch(run.stdout, INSTALLED);
  assert.doesNotMatch(run.stdout, /already the newest|^after:/m);
  assert.equal(run.lock, run.lockAtStart);
  assert.equal(run.runFolders.length, 1);
}

test("catches: a refresh with the network off installs nix's cached newer commits and exits 0", () => {
  const run = runRefresh({ upstream: "unreachable", resolved: NEWER });
  assertRefused(run, /^error: the upstream of advisories-rustsec cannot be reached \(.*upstream\.log\); flake\.lock/);
});

test("a refresh with the network off is refused when nix finds nothing newer in its cache", () => {
  const run = runRefresh({ upstream: "unreachable" });
  assertRefused(run, /^error: the upstream of advisories-rustsec cannot be reached /);
});

test("a new lock that does not pin the upstream's newest commits is refused", () => {
  const run = runRefresh({ upstream: NEWEST, resolved: NEWER });
  assertRefused(run, /^error: the new lock does not pin the upstream's newest commits \(.*\): Nix answered from /);
  assert.match(run.stderr, /; flake\.lock is unchanged; run .* again later$/m);
});

test("a lock nix left unmoved while the upstream has newer commits is refused, not called the newest", () => {
  const run = runRefresh({ upstream: NEWER });
  assertRefused(run, /^error: the new lock does not pin the upstream's newest commits /);
});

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
