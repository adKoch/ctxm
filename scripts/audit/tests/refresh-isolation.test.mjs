// No configuration or variable of the checkout, the home or the caller reaches the refresh's question to the upstreams
// (ask_upstream_head in scripts/update-advisories.sh): a URL rewrite would send it elsewhere, unchecked certificates
// would let anyone answer. The git stand-in reads configuration where git does and answers a rewritten or unchecked
// question with someone else's commit, so without the isolation each case is refused instead of installing.
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { runRefresh } from "./refresh-run.mjs";

const NEWER = { rustsec: "c".repeat(40), github: "d".repeat(40) };
const REWRITE = '[url "https://mirror.example/"]\n\tinsteadOf = https://github.com/\n';
const SSH_REWRITE = '[url "git@github.com:"]\n\tinsteadOf = https://github.com/\n';

/**
 * The refresh asked the true upstreams: it installed the lock pinning their newest commits.
 * @param {ReturnType<typeof import("./refresh-run.mjs").runRefresh>} run
 */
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

/**
 * @param {{ plant?: Parameters<typeof runRefresh>[0]["plant"], callerEnvironment?: Record<string, string> }} hostile
 */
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

const SOMEONE_ELSE = { rustsec: "9".repeat(40), github: "9".repeat(40) };

/**
 * The refresh got no answer it could use: nothing installed, though nix resolved the commits someone else answers
 * with, so without the refusal the lock pinning them would be installed.
 * @param {ReturnType<typeof import("./refresh-run.mjs").runRefresh>} run
 */
function assertNotAnswered(run) {
  assert.equal(run.status, 1, run.stdout);
  assert.match(
    run.stderr,
    /^error: the upstream of advisories-rustsec cannot be reached \(.*upstream\.log\); flake\.lock/,
  );
  assert.equal(run.lock, run.lockAtStart);
}

// catches: GIT_CONFIG_NOSYSTEM is dropped, and a rewrite in the system's git configuration sends the question
// elsewhere.
test("an insteadOf in the system's git configuration does not send the question elsewhere", () => {
  /** @param {{ root: string, home: string, scratch: string }} places */
  const plant = ({ scratch }) => plantFile(join(scratch, "stand-in-marks"), "system-gitconfig", REWRITE);
  assertInstalled(refreshWith({ plant }));
});

// catches: only ~/.gitconfig is kept out, and the home's second configuration file is read.
test("a rewrite in the caller's ~/.config/git/config does not reach git", () => {
  assertInstalled(refreshWith({ plant: ({ home }) => plantFile(join(home, ".config", "git"), "config", REWRITE) }));
});

// catches: http.followRedirects=false is dropped, and whoever GitHub's answer redirects to names the newest commit.
test("a redirect is not followed", () => {
  assertNotAnswered(runRefresh({ upstream: NEWER, upstreamAsks: "redirect", resolved: SOMEONE_ELSE }));
});

// catches: GIT_TERMINAL_PROMPT=0 is dropped, and git asks whoever sits at the terminal for a user and goes on.
test("an upstream that asks for credentials gets none, and no one is asked", () => {
  assertNotAnswered(runRefresh({ upstream: NEWER, upstreamAsks: "credentials", resolved: SOMEONE_ELSE }));
});

// catches: a proxy of the caller carries the question (owner: the refresh connects directly, no proxy).
test("the caller's proxy variables do not reach git", () => {
  const callerEnvironment = {
    HTTPS_PROXY: "http://127.0.0.1:9",
    https_proxy: "http://127.0.0.1:9",
    ALL_PROXY: "socks5://127.0.0.1:9",
  };
  assertInstalled(refreshWith({ callerEnvironment }));
});

// catches: a certificate store the caller names vouches for the upstream instead of the one git finds by itself.
test("a certificate store named in the caller's variables does not reach git", () => {
  for (const variable of ["SSL_CERT_FILE", "SSL_CERT_DIR", "GIT_SSL_CAINFO", "GIT_SSL_CAPATH", "CURL_CA_BUNDLE"]) {
    assertInstalled(refreshWith({ callerEnvironment: { [variable]: "/caller/store" } }));
  }
});

// catches: the transport settings are dropped: no other setting of the refresh fails without them, since each
// rewrite they would stop is already kept out, so only git's own settings show them.
test("git is asked with every transport but HTTPS refused", () => {
  let marks = "";
  const run = refreshWith({ plant: ({ scratch }) => (marks = join(scratch, "stand-in-marks")) });
  assertInstalled(run);
  const settings = readFileSync(join(marks, "git-settings"), "utf8").split("\n");
  assert.ok(settings.indexOf("protocol.allow=never") >= 0, settings.join(" "));
  assert.ok(settings.indexOf("protocol.https.allow=always") > settings.indexOf("protocol.allow=never"));
  assert.deepEqual(settings.filter((setting) => /^protocol\./.test(setting)).length, 4, "two settings a question");
});
