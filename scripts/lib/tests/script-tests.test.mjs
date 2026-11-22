// The entry scripts that run the tests of scripts/ refuse to run when the test files are not the ones
// scripts/lib/script-tests.sh names: one missing, one not named, one that holds no test. Each case runs a scratch
// copy of scripts/, whose test files are stand-ins, inside the shell the script needs and inside a budget already:
// no shell is entered. But for the last case `node` is a stand-in that only leaves a mark, so a refusal shows that
// nothing was started: no test, and no browser check.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { copyScripts, scriptEnvironment } from "./scratch.mjs";

const IN_BROWSER_SHELL = { CTXM_SHELL: "browser", CTXM_DEVSHELL: "1" };
const IN_DEV_SHELL = { CTXM_DEVSHELL: "1" };
const ESCAPE = String.fromCharCode(27);

/** Writes a `node` that only leaves the mark `node-started`, and returns a PATH with it first. */
function pathWithMarkingNode(root) {
  const bin = join(root, "..", "bin");
  mkdirSync(bin);
  writeFileSync(join(bin, "node"), '#!/usr/bin/env bash\n: >"$(dirname "$0")/node-started"\n');
  chmodSync(join(bin, "node"), 0o755);
  return `${bin}:${process.env.PATH ?? ""}`;
}

/** Runs the copy's script with the shell's mark set, inside a budget, and returns its status and output. */
function runScript(root, script, variables) {
  const run = spawnSync("bash", [join(root, "scripts", script)], {
    cwd: root,
    encoding: "utf8",
    env: scriptEnvironment(root, { CTXM_WITHIN_BUDGET: "1", ...variables }),
  });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr };
}

/** Runs it with the marking `node` and returns the run and whether any `node` was started. */
function runWithoutNode(root, script, shellMark) {
  const run = runScript(root, script, { ...shellMark, PATH: pathWithMarkingNode(root) });
  return { ...run, nodeStarted: existsSync(join(root, "..", "bin", "node-started")) };
}

/** A refusal: exit 1 and one `error:` line that starts and ends as given, and no `node` started. */
function assertRefused(run, start, consequence) {
  assert.equal(run.status, 1, run.stdout + run.stderr);
  const lines = run.stderr.trim().split("\n");
  assert.equal(lines.length, 1, run.stderr);
  assert.ok(lines[0].startsWith(`error: ${start};`), lines[0]);
  assert.ok(lines[0].endsWith(`; ${consequence}`), lines[0]);
  assert.equal(run.nodeStarted, false, "node was started");
}

// catches: guards.test.mjs renamed away while the other guard tests remain, and the browser check starts browsers.
test("the browser check with its guards' decisions test renamed away starts no browser", () => {
  const root = copyScripts("script-tests");
  const tests = join(root, "scripts", "browser", "tests");
  renameSync(join(tests, "guards.test.mjs"), join(tests, "guards.moved"));
  const run = runWithoutNode(root, "browser-check.sh", IN_BROWSER_SHELL);
  assertRefused(run, "test files missing: scripts/browser/tests/guards.test.mjs", "no browser was started");
});

// catches: start.test.mjs deleted while the other guard tests remain, and the browser check starts browsers.
test("the browser check without its start test starts no browser", () => {
  const root = copyScripts("script-tests");
  rmSync(join(root, "scripts", "browser", "tests", "start.test.mjs"));
  const run = runWithoutNode(root, "browser-check.sh", IN_BROWSER_SHELL);
  assertRefused(run, "test files missing: scripts/browser/tests/start.test.mjs", "no browser was started");
});

// catches: a guard test nobody named in scripts/lib/script-tests.sh is never run, and the browser check starts.
test("the browser check with a guard test that is not named starts no browser", () => {
  const root = copyScripts("script-tests");
  writeFileSync(join(root, "scripts", "browser", "tests", "new-guard.test.mjs"), "");
  const run = runWithoutNode(root, "browser-check.sh", IN_BROWSER_SHELL);
  const unnamed = "test files not named in scripts/lib/script-tests.sh: scripts/browser/tests/new-guard.test.mjs";
  assertRefused(run, unnamed, "no browser was started");
});

// catches: one test file of the scripts deleted while others remain, and scripts/test.sh passes without it.
test("the unit tests without one of the scripts' test files run no test", () => {
  const root = copyScripts("script-tests");
  rmSync(join(root, "scripts", "browser", "tests", "at-exit.test.mjs"));
  const run = runWithoutNode(root, "test.sh", IN_DEV_SHELL);
  assertRefused(run, "test files missing: scripts/browser/tests/at-exit.test.mjs", "no test was run");
  assert.equal(run.stdout, "");
});

// catches: a test file nobody named in scripts/lib/script-tests.sh is never run, and scripts/test.sh passes.
test("the unit tests with a test file that is not named run no test", () => {
  const root = copyScripts("script-tests");
  writeFileSync(join(root, "scripts", "audit", "new.test.mjs"), "");
  const run = runWithoutNode(root, "test.sh", IN_DEV_SHELL);
  const unnamed = "test files not named in scripts/lib/script-tests.sh: scripts/audit/new.test.mjs";
  assertRefused(run, unnamed, "no test was run");
  assert.equal(run.stdout, "");
});

// catches: the name of a test file in a checkout reaches the terminal as a control sequence through the refusal.
test("a test file that is not named is refused with its name quoted, never as a control sequence", () => {
  const root = copyScripts("script-tests");
  writeFileSync(join(root, "scripts", "lib", "tests", `clear${ESCAPE}[2J.test.mjs`), "");
  const run = runWithoutNode(root, "test.sh", IN_DEV_SHELL);
  assertRefused(
    run,
    "test files not named in scripts/lib/script-tests.sh: $'scripts/lib/tests/clear\\E[2J.test.mjs'",
    "no test was run",
  );
  assert.equal(run.stderr.includes(ESCAPE), false);
});

// catches: a test file emptied of its tests counts as one passing test (Node 24), and scripts/test.sh passes.
test("the unit tests with a test file that holds no test fail and name the file", () => {
  const root = copyScripts("script-tests");
  writeFileSync(join(root, "scripts", "audit", "tests", "escaping.test.mjs"), "// every test was taken out\n");
  const run = runScript(root, "test.sh", IN_DEV_SHELL);
  assert.equal(run.status, 1, run.stdout + run.stderr);
  const [named, refusal, ...more] = run.stderr.trim().split("\n");
  assert.match(named, /^ok [0-9]+ - scripts\/audit\/tests\/escaping\.test\.mjs$/);
  assert.equal(refusal, "error: a test file of the scripts (above) holds no test");
  assert.deepEqual(more, []);
});
