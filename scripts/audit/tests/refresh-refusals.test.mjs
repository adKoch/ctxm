// scripts/update-advisories.sh's refusals: a refresh that did not reach the upstream reports no data and leaves
// flake.lock as it was. Nix itself answers from its cache then (a warning, exit 0), so each case is set up so that
// without its refusal the refresh would install the lock nix wrote and say it pins the new data.
import assert from "node:assert/strict";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { runRefresh } from "./refresh-run.mjs";
import { MARKS } from "./written-files.mjs";

const NEWER = { rustsec: "c".repeat(40), github: "d".repeat(40) };
const NEWEST = { rustsec: "e".repeat(40), github: "f".repeat(40) };
const INSTALLED = /^flake\.lock pins the new data;/m;
const STAND_IN_NIX = fileURLToPath(new URL("./standins/nix", import.meta.url));

/**
 * A refusal: exit 1, one `error:` line matching the reason, no data reported, flake.lock unchanged.
 * @param {ReturnType<typeof import("./refresh-run.mjs").runRefresh>} run
 * @param {RegExp} reason
 */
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

// catches: new data that lost a control's advisory is installed (the controls skipped, or run on the data pinned
// now), and only the next audit refuses it.
test("new data without a control's advisory is refused, and flake.lock stays byte for byte", () => {
  for (const [ecosystem, known] of /** @type {["crates" | "npm", string][]} */ ([
    ["crates", "time 0\\.1\\.43 RUSTSEC-2020-0071"],
    ["npm", "lodash 4\\.17\\.20 GHSA-35jh-r3h4-6jhm"],
  ])) {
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

// catches: a refresh stopped after the fetch leaves flake.lock half written, or already replaced.
test("a refresh interrupted after the new data was fetched keeps the old lock", () => {
  /** @param {{ root: string, home: string, scratch: string }} places */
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
    (/** @type {any} */ lock) => Object.assign(lock.nodes["advisories-rustsec"].original, { ref: "main" }),
    (/** @type {any} */ lock) =>
      Object.assign(lock.nodes["advisories-rustsec"].original, { type: "git", url: "https://example.org/x" }),
    (/** @type {any} */ lock) => delete lock.nodes.root.inputs["advisories-rustsec"],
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
  /** @param {{ root: string, home: string, scratch: string }} places */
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

// catches: a .cache/ on another file system than flake.lock is found only when the new lock is renamed over it, after
// the upstreams were asked and the new data downloaded (R3-4).
test("a .cache/ on another file system than flake.lock is refused before any upstream is asked", () => {
  const otherDevice = '#!/usr/bin/env bash\nif [[ "$*" == *update-advisories/run.* ]]; then echo 99; else echo 1; fi\n';
  let gitAsked = "";
  /** @param {{ root: string, home: string, scratch: string }} places */
  const plant = ({ scratch }) => {
    writeFileSync(join(scratch, "bin", "stat"), otherDevice, { mode: 0o755 });
    gitAsked = join(scratch, MARKS, "git-settings");
  };
  const run = runRefresh({ upstream: NEWER, resolved: NEWER, plant });
  assertRefused(
    run,
    /^error: \.cache\/update-advisories\/run\.[^ ]+ is on another file system than flake\.lock, so the lock cannot be replaced in one step; flake\.lock is unchanged; keep \.cache\/ inside the checkout's file system\n$/,
  );
  assert.doesNotMatch(run.stdout, /^before:/m);
  assert.equal(existsSync(gitAsked), false, "git was asked");
});
