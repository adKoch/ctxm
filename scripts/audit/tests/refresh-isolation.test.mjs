// No configuration or variable of the checkout, the home or the caller reaches the refresh's question to the upstreams
// (ask_upstream_head in scripts/update-advisories.sh): a URL rewrite would send it elsewhere, unchecked certificates
// would let anyone answer. The git stand-in reads configuration where git does and answers a rewritten or unchecked
// question with someone else's commit, so without the isolation each case is refused instead of installing.
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { runRefresh } from "./refresh-run.mjs";

const NEWER = { rustsec: "c".repeat(40), github: "d".repeat(40) };
const REWRITE = '[url "https://mirror.example/"]\n\tinsteadOf = https://github.com/\n';
const SSH_REWRITE = '[url "git@github.com:"]\n\tinsteadOf = https://github.com/\n';

/** The refresh asked the true upstreams: it installed the lock pinning their newest commits. */
function assertInstalled(run) {
  assert.equal(run.status, 0, run.stderr);
  assert.match(run.stdout, /^flake\.lock pins the new data;/m);
  assert.match(run.lock, new RegExp(NEWER.rustsec));
  assert.match(run.lock, new RegExp(NEWER.github));
}

/** @param {string} folder @param {string} name @param {string} text */
function plantFile(folder, name, text) {
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, name), text);
}

/** @param {{ plant?: Parameters<typeof runRefresh>[0]["plant"], callerEnvironment?: Record<string, string> }} hostile */
function refreshWith(hostile) {
  return runRefresh({ upstream: NEWER, resolved: NEWER, ...hostile });
}

test("an insteadOf in the checkout's .git/config does not send the question elsewhere", () => {
  assertInstalled(refreshWith({ plant: ({ root }) => plantFile(join(root, ".git"), "config", REWRITE) }));
});

test("an SSH rewrite in the caller's home does not reach git", () => {
  assertInstalled(refreshWith({ plant: ({ home }) => plantFile(home, ".gitconfig", SSH_REWRITE) }));
});

test("a rewrite carried in GIT_CONFIG_COUNT, KEY and VALUE does not reach git", () => {
  const callerEnvironment = {
    GIT_CONFIG_COUNT: "1",
    GIT_CONFIG_KEY_0: "url.https://mirror.example/.insteadOf",
    GIT_CONFIG_VALUE_0: "https://github.com/",
  };
  assertInstalled(refreshWith({ callerEnvironment }));
});

test("a rewrite carried in GIT_CONFIG_PARAMETERS does not reach git", () => {
  const callerEnvironment = { GIT_CONFIG_PARAMETERS: "'url.https://mirror.example/.insteadof'='https://github.com/'" };
  assertInstalled(refreshWith({ callerEnvironment }));
});

test("GIT_SSL_NO_VERIFY of the caller does not turn off the certificate check", () => {
  assertInstalled(refreshWith({ callerEnvironment: { GIT_SSL_NO_VERIFY: "1" } }));
});
