// The entry scripts that run the tests of scripts/ refuse to run when the test files are not the ones
// scripts/lib/script-tests.sh names: one missing, one not named, one that holds no test; scripts/test.sh also when
// the server's tests would run without the built web UI. Each case runs a scratch copy of scripts/, whose test files
// are stand-ins, inside the shell the script needs and inside a budget already: no shell is entered. But for the
// test that holds none, `node` and `cargo` are stand-ins that only leave a mark, so a refusal shows that nothing
// was started: no test, and no browser check.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { copyScripts, flakeHashOf, scriptEnvironment } from "./scratch.mjs";

/**
 * What the browser shell sets, for the copy at that root.
 * @param {string} root
 */
const inBrowserShell = (root) => ({ CTXM_SHELL: "browser", CTXM_FLAKE_HASH: flakeHashOf(root), CTXM_DEVSHELL: "1" });
const IN_DEV_SHELL = { CTXM_DEVSHELL: "1" };
const ESCAPE = String.fromCharCode(27);
const MARKING_TOOLS = ["node", "cargo"];

/**
 * Writes a `node` and a `cargo` that only leave the mark `tool-started`, and returns a PATH with them first.
 * @param {string} root
 */
function pathWithMarkingTools(root) {
  const bin = join(root, "..", "bin");
  mkdirSync(bin);
  for (const tool of MARKING_TOOLS) {
    writeFileSync(join(bin, tool), '#!/usr/bin/env bash\n: >"$(dirname "$0")/tool-started"\n');
    chmodSync(join(bin, tool), 0o755);
  }
  return `${bin}:${process.env.PATH ?? ""}`;
}

/**
 * Runs the copy's script with the shell's mark set, inside a budget, and returns its status and output.
 * @param {string} root
 * @param {string} script
 * @param {Record<string, string>} variables
 */
function runScript(root, script, variables) {
  const run = spawnSync("bash", [join(root, "scripts", script)], {
    cwd: root,
    encoding: "utf8",
    env: scriptEnvironment(root, { CTXM_WITHIN_BUDGET: "1", ...variables }),
  });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr };
}

/**
 * Runs it with the marking tools and returns the run and whether any `node` or `cargo` was started.
 * @param {string} root
 * @param {string} script
 * @param {Record<string, string>} shellMark
 */
function runWithoutTools(root, script, shellMark) {
  const run = runScript(root, script, { ...shellMark, PATH: pathWithMarkingTools(root) });
  return { ...run, toolStarted: existsSync(join(root, "..", "bin", "tool-started")) };
}

/**
 * A refusal: exit 1 and one `error:` line that starts and ends as given, and no tool started.
 * @param {ReturnType<typeof runWithoutTools>} run
 * @param {string} start
 * @param {string} consequence
 */
function assertRefused(run, start, consequence) {
  assert.equal(run.status, 1, run.stdout + run.stderr);
  const lines = run.stderr.trim().split("\n");
  assert.equal(lines.length, 1, run.stderr);
  assert.ok(lines[0].startsWith(`error: ${start};`), lines[0]);
  assert.ok(lines[0].endsWith(`; ${consequence}`), lines[0]);
  assert.equal(run.toolStarted, false, "node or cargo was started");
}

// catches: guards.test.mjs renamed away while the other guard tests remain, and the browser check starts browsers.
test("the browser check with its guards' decisions test renamed away starts no browser", () => {
  const root = copyScripts("script-tests");
  const tests = join(root, "scripts", "browser", "tests");
  renameSync(join(tests, "guards.test.mjs"), join(tests, "guards.moved"));
  const run = runWithoutTools(root, "browser-check.sh", inBrowserShell(root));
  assertRefused(run, "test files missing: scripts/browser/tests/guards.test.mjs", "no browser was started");
});

// catches: start.test.mjs deleted while the other guard tests remain, and the browser check starts browsers.
test("the browser check without its start test starts no browser", () => {
  const root = copyScripts("script-tests");
  rmSync(join(root, "scripts", "browser", "tests", "start.test.mjs"));
  const run = runWithoutTools(root, "browser-check.sh", inBrowserShell(root));
  assertRefused(run, "test files missing: scripts/browser/tests/start.test.mjs", "no browser was started");
});

// catches: a guard test nobody named in scripts/lib/script-tests.sh is never run, and the browser check starts.
test("the browser check with a guard test that is not named starts no browser", () => {
  const root = copyScripts("script-tests");
  writeFileSync(join(root, "scripts", "browser", "tests", "new-guard.test.mjs"), "");
  const run = runWithoutTools(root, "browser-check.sh", inBrowserShell(root));
  const unnamed = "test files not named in scripts/lib/script-tests.sh: scripts/browser/tests/new-guard.test.mjs";
  assertRefused(run, unnamed, "no browser was started");
});

// catches: one test file of the scripts deleted while others remain, and scripts/test.sh passes without it.
test("the unit tests without one of the scripts' test files run no test", () => {
  const root = copyScripts("script-tests");
  rmSync(join(root, "scripts", "browser", "tests", "at-exit.test.mjs"));
  const run = runWithoutTools(root, "test.sh", IN_DEV_SHELL);
  assertRefused(run, "test files missing: scripts/browser/tests/at-exit.test.mjs", "no test was run");
  assert.equal(run.stdout, "");
});

// catches: a test file nobody named in scripts/lib/script-tests.sh is never run, and scripts/test.sh passes.
test("the unit tests with a test file that is not named run no test", () => {
  const root = copyScripts("script-tests");
  writeFileSync(join(root, "scripts", "audit", "new.test.mjs"), "");
  const run = runWithoutTools(root, "test.sh", IN_DEV_SHELL);
  const unnamed = "test files not named in scripts/lib/script-tests.sh: scripts/audit/new.test.mjs";
  assertRefused(run, unnamed, "no test was run");
  assert.equal(run.stdout, "");
});

// catches: the name of a test file in a checkout reaches the terminal as a control sequence through the refusal.
test("a test file that is not named is refused with its name quoted, never as a control sequence", () => {
  const root = copyScripts("script-tests");
  writeFileSync(join(root, "scripts", "lib", "tests", `clear${ESCAPE}[2J.test.mjs`), "");
  const run = runWithoutTools(root, "test.sh", IN_DEV_SHELL);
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
  assert.equal(
    run.stderr,
    "error: test files holding no test: scripts/audit/tests/escaping.test.mjs; put their tests back, or take them out of scripts/lib/script-tests.sh and remove them; the tests of the scripts fail\n",
  );
});

// catches: a folder under scripts/ that cannot be read hides the test files in it, and scripts/test.sh passes.
test("the unit tests with a folder of scripts/ that cannot be read run no test", () => {
  const root = copyScripts("script-tests");
  const locked = join(root, "scripts", "audit", "locked");
  mkdirSync(locked, { mode: 0o000 });
  const run = runWithoutTools(root, "test.sh", IN_DEV_SHELL);
  // Readable again before the copy is removed.
  chmodSync(locked, 0o755);
  assert.equal(run.status, 1, run.stdout + run.stderr);
  const [unread, refusal, ...more] = run.stderr.trim().split("\n");
  assert.match(unread, /scripts\/audit\/locked.*Permission denied/);
  assert.match(refusal, /^error: the test files under scripts could not all be listed \(above\);.*; no test was run$/);
  assert.deepEqual(more, []);
  assert.equal(run.toolStarted, false, "node or cargo was started");
});

// catches: the server's tests run without web/dist and fail on a page that was not served, saying nothing of why.
test("the unit tests without the built web UI run no test and say to build it first", () => {
  const root = copyScripts("script-tests");
  writeFileSync(join(root, "Cargo.toml"), "");
  mkdirSync(join(root, "web"));
  writeFileSync(join(root, "web", "package.json"), "{}\n");
  const run = runWithoutTools(root, "test.sh", IN_DEV_SHELL);
  assertRefused(run, "web/dist is missing: the server's tests need the built web UI", "no test was run");
  assert.ok(run.stderr.includes("; run scripts/build.sh first;"), run.stderr);
});

// catches: an empty or half-written web/dist passes for a build, and the server's tests fail on a page not served.
test("the unit tests with an empty web/dist run no test and say its index.html is missing", () => {
  const root = copyScripts("script-tests");
  writeFileSync(join(root, "Cargo.toml"), "");
  mkdirSync(join(root, "web", "dist"), { recursive: true });
  writeFileSync(join(root, "web", "package.json"), "{}\n");
  const run = runWithoutTools(root, "test.sh", IN_DEV_SHELL);
  const start =
    "web/dist has no index.html, so its build is empty or unfinished: the server's tests need the built web UI";
  assertRefused(run, start, "no test was run");
  assert.ok(run.stderr.includes("; run scripts/build.sh first;"), run.stderr);
});
