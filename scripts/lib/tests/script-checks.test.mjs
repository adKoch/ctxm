// The lint and format steps for scripts/' own files (scripts/lib/script-checks.sh), run in a scratch copy whose path
// holds a space. The Node stand-ins' steps run the dev shell's Biome and web/'s tsc, linked into the copy, on two
// stand-ins of one name in different folders: each is its own copy, so a finding names its own stand-in, and a
// format puts back only the stand-in it changed. Lint refuses a stand-in it cannot check, and a folder it cannot read.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, readdirSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { copyScripts, REPO_ROOT, scriptEnvironment } from "./scratch.mjs";

const TIDY_TWIN = '#!/usr/bin/env node\nconsole.log("the tidy twin");\n';
const UNTIDY_TWIN = "#!/usr/bin/env node\nconst   twin  =   1;\nconsole.log(twin);\n";
const FORMATTED_TWIN = "#!/usr/bin/env node\nconst twin = 1;\nconsole.log(twin);\n";
// Sorted first, so a single copy per name would hold the tidy one, checked last, and hide this one.
const UNTIDY_PATH = "scripts/audit/tests/standins/twin";
const TIDY_PATH = "scripts/lib/tests/standins/twin";
const SOURCING = [
  'cd "$(dirname "$0")"',
  "source scripts/lib/common.sh",
  "source scripts/lib/web.sh",
  "source scripts/lib/script-checks.sh",
].join("; ");
// No case waits without a limit: one that hangs ends here, with no status.
const LONGEST_CASE_MILLISECONDS = 120_000;

/**
 * A copy with web/'s packages linked in and the two twins written, and how to read a file of it.
 * @param {string} name
 */
function copyWithTwins(name) {
  const root = copyScripts(`script checks ${name}`);
  mkdirSync(join(root, "web"));
  symlinkSync(join(REPO_ROOT, "web", "node_modules"), join(root, "web", "node_modules"));
  writeFileSync(join(root, UNTIDY_PATH), UNTIDY_TWIN);
  writeFileSync(join(root, TIDY_PATH), TIDY_TWIN);
  return { root, read: (/** @type {string} */ path) => readFileSync(join(root, path), "utf8") };
}

/**
 * Runs the bash code in the copy after sourcing the helpers, inside the dev shell.
 * @param {string} root
 * @param {string} code
 */
function runInCopy(root, code) {
  const caseScript = join(root, "case.sh");
  writeFileSync(caseScript, ["#!/usr/bin/env bash", SOURCING, code, ""].join("\n"), { mode: 0o755 });
  const run = spawnSync(caseScript, {
    timeout: LONGEST_CASE_MILLISECONDS,
    cwd: root,
    env: scriptEnvironment(root, { CTXM_DEVSHELL: "1" }),
    encoding: "utf8",
  });
  return { status: run.status, output: run.stdout + run.stderr, stderr: run.stderr };
}

/** @param {string} root */
function copiesLeft(root) {
  return readdirSync(join(root, ".cache", "script-standins"));
}

// catches: two Node stand-ins of one name share one copy, so lint checks only the last one and passes the other, or
// names the copy alone, not the stand-in.
test("lint of two Node stand-ins of one name fails on the badly formatted one, naming it", () => {
  const { root } = copyWithTwins("lint");
  const run = runInCopy(root, "check_node_standins");
  assert.equal(run.status, 1, run.output);
  assert.ok(run.output.includes(`${UNTIDY_PATH}.mjs`), run.output);
  assert.equal(run.output.includes(`${TIDY_PATH}.mjs`), false, run.output);
  assert.match(run.stderr, /\nerror: Node stand-ins fail the check \(above, .*; fix the stand-in itself\n$/);
  assert.deepEqual(copiesLeft(root), []);
});

// catches: two Node stand-ins of one name share one copy, so format writes one stand-in's content over the other.
test("format of two Node stand-ins of one name changes the badly formatted one and no other", () => {
  const { root, read } = copyWithTwins("format");
  const run = runInCopy(root, "format_node_standins");
  assert.equal(run.status, 0, run.output);
  assert.equal(read(UNTIDY_PATH), FORMATTED_TWIN);
  assert.equal(read(TIDY_PATH), TIDY_TWIN);
  assert.deepEqual(copiesLeft(root), []);
});

/**
 * Runs the copy's scripts/lint.sh inside the dev shell and a budget, so no shell is entered.
 * @param {string} root
 */
function runLint(root) {
  const run = spawnSync("bash", [join(root, "scripts", "lint.sh")], {
    timeout: LONGEST_CASE_MILLISECONDS,
    cwd: root,
    env: scriptEnvironment(root, { CTXM_DEVSHELL: "1", CTXM_WITHIN_BUDGET: "1" }),
    encoding: "utf8",
  });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr };
}

// catches: a stand-in whose first line starts neither node nor bash is checked by no tool, and lint passes.
test("lint refuses a stand-in run by neither node nor bash, naming it", () => {
  const root = copyScripts("script checks interpreter");
  writeFileSync(join(root, "scripts/audit/tests/standins/plain"), "#!/bin/sh\necho plain\n");
  const run = runLint(root);
  assert.equal(run.status, 1, run.stdout + run.stderr);
  assert.equal(
    run.stderr,
    "error: stand-ins run by neither node nor bash: scripts/audit/tests/standins/plain; start each with" +
      " #!/usr/bin/env node or #!/usr/bin/env bash, so lint checks it\n",
  );
});

// catches: a folder under scripts/ that cannot be read hides the shell scripts and stand-ins in it, and lint passes.
test("lint with a folder of scripts/ that cannot be read fails, naming the folder", () => {
  const root = copyScripts("script checks unreadable");
  const locked = join(root, "scripts", "audit", "locked");
  mkdirSync(locked, { mode: 0o000 });
  const run = runLint(root);
  // Readable again before the copy is removed.
  chmodSync(locked, 0o755);
  assert.equal(run.status, 1, run.stdout + run.stderr);
  const errors = run.stderr.split("\n").filter((line) => line.startsWith("error:"));
  assert.deepEqual(errors, [
    "error: the files under scripts/ could not all be listed (above): scripts/audit/locked; make every folder there" +
      " readable, or the files in it go unchecked",
  ]);
  assert.match(run.stderr, /scripts\/audit\/locked.*Permission denied/);
});
