// The entry scripts that run the scripts' Node tests refuse to run when a test file named in
// scripts/lib/script-tests.sh is missing, though others are found. Each case runs a scratch copy of scripts/, with one
// file taken away, inside the shell the script needs and inside a budget already: no shell is entered, no browser
// is needed.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, renameSync, rmSync } from "node:fs";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";

const REPO_ROOT = fileURLToPath(new URL("../../../", import.meta.url));
const SCRATCH_PARENT = join(REPO_ROOT, ".cache", "script-tests");

/** A copy of scripts/ under .cache/script-tests/, removed after this file's tests. @returns {string} its root */
function makeScratchCopy() {
  mkdirSync(SCRATCH_PARENT, { recursive: true });
  const folder = mkdtempSync(join(SCRATCH_PARENT, "script-tests-"));
  after(() => rmSync(folder, { recursive: true, force: true }));
  const root = join(folder, "repo");
  cpSync(join(REPO_ROOT, "scripts"), join(root, "scripts"), { recursive: true });
  return root;
}

/** Runs the copy's script with the shell's mark set and returns its status and output. */
function runScript(root, script, shellMark) {
  const { CTXM_ENTERED_SHELL, CTXM_SHELL, CTXM_DEVSHELL, ...caller } = process.env;
  const run = spawnSync("bash", [join(root, "scripts", script)], {
    cwd: root,
    encoding: "utf8",
    env: { ...caller, ...shellMark, CTXM_WITHIN_BUDGET: "1" },
  });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr };
}

/** A refusal: exit 1 and one `error:` line that names the missing file and says what did not happen. */
function assertRefused(run, missing, consequence) {
  assert.equal(run.status, 1, run.stdout + run.stderr);
  const lines = run.stderr.trim().split("\n");
  assert.equal(lines.length, 1, run.stderr);
  assert.ok(lines[0].startsWith(`error: test files missing: ${missing};`), lines[0]);
  assert.ok(lines[0].endsWith(`; ${consequence}`), lines[0]);
}

// catches: guards.test.mjs renamed away while the other guard tests remain, and the browser check starts browsers.
test("the browser check with its guards' decisions test renamed away starts no browser", () => {
  const root = makeScratchCopy();
  const tests = join(root, "scripts", "browser", "tests");
  renameSync(join(tests, "guards.test.mjs"), join(tests, "guards.moved"));
  const run = runScript(root, "browser-check.sh", { CTXM_SHELL: "browser", CTXM_DEVSHELL: "1" });
  assertRefused(run, "scripts/browser/tests/guards.test.mjs", "no browser was started");
  assert.equal(existsSync(join(root, ".cache", "browser-check")), false);
});

// catches: start.test.mjs deleted while the other guard tests remain, and the browser check starts browsers.
test("the browser check without its start test starts no browser", () => {
  const root = makeScratchCopy();
  rmSync(join(root, "scripts", "browser", "tests", "start.test.mjs"));
  const run = runScript(root, "browser-check.sh", { CTXM_SHELL: "browser", CTXM_DEVSHELL: "1" });
  assertRefused(run, "scripts/browser/tests/start.test.mjs", "no browser was started");
  assert.equal(existsSync(join(root, ".cache", "browser-check")), false);
});

// catches: one test file of the scripts deleted while others remain, and scripts/test.sh passes without it.
test("the unit tests without one of the scripts' test files run no test", () => {
  const root = makeScratchCopy();
  rmSync(join(root, "scripts", "browser", "tests", "at-exit.test.mjs"));
  const run = runScript(root, "test.sh", { CTXM_DEVSHELL: "1" });
  assertRefused(run, "scripts/browser/tests/at-exit.test.mjs", "no test was run");
  assert.equal(run.stdout, "");
});
