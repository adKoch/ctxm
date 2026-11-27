// scripts/update-advisories.sh's refusals: a refresh that did not reach the upstream reports no data and leaves
// flake.lock as it was. Nix itself answers from its cache then (a warning, exit 0), so each case is set up so that
// without its refusal the refresh would install the lock nix wrote and say it pins the new data.
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { PINNED, runRefresh } from "./refresh-run.mjs";

const NEWER = { rustsec: "c".repeat(40), github: "d".repeat(40) };
const NEWEST = { rustsec: "e".repeat(40), github: "f".repeat(40) };
const INSTALLED = /^flake\.lock pins the new data;/m;
const STAND_IN_NIX = fileURLToPath(new URL("./standins/nix", import.meta.url));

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

// catches: new data that lost a control's advisory is installed (the controls skipped, or run on the data pinned
// now), and only the next audit refuses it.
test("new data without a control's advisory is refused, and flake.lock stays byte for byte", () => {
  for (const [ecosystem, known] of [
    ["crates", "time 0\\.1\\.43 RUSTSEC-2020-0071"],
    ["npm", "lodash 4\\.17\\.20 GHSA-35jh-r3h4-6jhm"],
  ]) {
    const run = runRefresh({ upstream: NEWER, resolved: NEWER, dataWithoutControl: ecosystem });
    const reason = `^error: the new data fails the audit's controls: the ${ecosystem} advisory data does not find ${known} in `;
    assert.equal(run.status, 1, run.stdout);
    assert.match(run.stderr, new RegExp(reason));
    assert.match(
      run.stderr,
      /; flake\.lock is unchanged; report the log .*\(\.cache\/update-advisories\/run\.[^/]+\/controls\.log\)\n$/,
    );
    assert.equal(run.stderr.trim().split("\n").length, 1, run.stderr);
    assert.match(run.stdout, /^after: /m);
    assert.doesNotMatch(run.stdout, INSTALLED);
    assert.equal(run.lock, run.lockAtStart);
    assert.deepEqual(run.writtenOutsideCache, []);
  }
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

// catches: a refresh stopped after the fetch leaves flake.lock half written, or already replaced.
test("a refresh interrupted after the new data was fetched keeps the old lock", () => {
  const stopWhenBuildingNewData = ({ scratch }) => {
    const nix = [
      "#!/usr/bin/env bash",
      'if [[ "$1" != develop || "$*" != *new.lock* ]]; then',
      `  exec ${JSON.stringify(STAND_IN_NIX)} "$@"`,
      "fi",
      `refresh="$(<${JSON.stringify(join(scratch, "refresh.pid"))})"`,
      'kill -TERM "$refresh"',
      'for _ in {1..100}; do kill -0 "$refresh" 2>/dev/null || break; sleep 0.05; done',
      "exit 1",
      "",
    ].join("\n");
    writeFileSync(join(scratch, "bin", "nix"), nix, { mode: 0o755 });
  };
  const run = runRefresh({
    upstream: NEWER,
    resolved: NEWER,
    plant: stopWhenBuildingNewData,
    wrapper: 'echo $$ >"$HOME/../refresh.pid"\nexec bash "$1"',
  });
  assert.equal(run.signal, "SIGTERM", `${run.status} ${run.stderr}`);
  assert.match(run.stdout, /^before: /m);
  assert.doesNotMatch(run.stdout, /^after: |^flake\.lock pins the new data;/m);
  assert.equal(run.lock, run.lockAtStart);
  assert.deepEqual(run.writtenOutsideCache, ["refresh.pid"]);
});

// catches: an input that follows a branch or is no GitHub repository is asked as if it were, or refused with jq's
// words lost and without saying the lock is as it was.
test("an advisory input that is not a GitHub input on its default branch is refused", () => {
  for (const change of [
    (lock) => Object.assign(lock.nodes["advisories-rustsec"].original, { ref: "main" }),
    (lock) => Object.assign(lock.nodes["advisories-rustsec"].original, { type: "git", url: "https://example.org/x" }),
    (lock) => delete lock.nodes.root.inputs["advisories-rustsec"],
  ]) {
    const run = runRefresh({ upstream: NEWER, resolved: NEWER, changeLock: change });
    assertRefused(
      run,
      /^error: advisories-rustsec is not a GitHub input on its default branch in flake\.lock \(\.cache\/update-advisories\/run\.[^/]+\/upstream\.log\); the refresh asks only those; flake\.lock is unchanged\n$/,
    );
  }
});

// catches: with a `:` in the checkout's path git's ceiling does not hold, and the checkout's .git/config (a URL
// rewrite) reaches the question to the upstream.
test("a checkout whose path holds a colon is refused before any upstream is asked", () => {
  const rewrite = '[url "https://mirror.example/"]\n\tinsteadOf = https://github.com/\n';
  const plant = ({ root }) => {
    mkdirSync(join(root, ".git"));
    writeFileSync(join(root, ".git", "config"), rewrite);
  };
  const run = runRefresh({ upstream: NEWER, resolved: NEWER, checkoutName: "check:out", plant });
  assertRefused(
    run,
    /^error: the checkout's path holds a ':', so git cannot be kept from reading the checkout's configuration /,
  );
  assert.match(run.stderr, /; flake\.lock is unchanged; refresh from a checkout whose path holds none\n$/);
  assert.doesNotMatch(run.stdout, /^before:/m);
});

// catches: a certificate git cannot check is reported as an upstream that cannot be reached, with the advice to
// refresh with the network.
test("a certificate git's own store does not vouch for is refused as that, not as no network", () => {
  const run = runRefresh({
    upstream: "uncertified",
    resolved: NEWER,
    callerEnvironment: { SSL_CERT_FILE: "/caller/store.pem" },
  });
  assertRefused(
    run,
    /^error: the certificate of the upstream of advisories-rustsec could not be checked \(.*upstream\.log\): /,
  );
  assert.match(run.stderr, /\(SSL_CERT_FILE, GIT_SSL_CAINFO\) is not passed on; flake\.lock is unchanged\n$/);
  assert.doesNotMatch(run.stderr, /cannot be reached|with the network/);
});
