// The focused forms of scripts/test.sh (docs/scripts.md, Focused test runs): a form runs only what it names, and one
// used another way than its usage line runs nothing. Each case runs a scratch copy of scripts/ inside the dev shell
// and inside a budget already. The tools a case names are stand-ins that only write down how they were started, so
// what a form ran is read from that list.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { copyScripts, scriptEnvironment } from "./scratch.mjs";

const RECORDING_TOOL = '#!/usr/bin/env bash\necho "$(basename "$0") $*" >>"$(dirname "$0")/started"\n';
const EVERY_TOOL = ["cargo", "node"];

/**
 * Writes the tools as stand-ins that write down their name and arguments, and returns a PATH with them first.
 * @param {string} root
 * @param {string[]} tools
 */
function pathWithRecordingTools(root, tools) {
  const bin = join(root, "..", "bin");
  mkdirSync(bin);
  for (const tool of tools) {
    writeFileSync(join(bin, tool), RECORDING_TOOL);
    chmodSync(join(bin, tool), 0o755);
  }
  return `${bin}:${process.env.PATH ?? ""}`;
}

/**
 * What the recording tools wrote down: one line per start, the tool and its arguments.
 * @param {string} root
 */
function readStarted(root) {
  const started = join(root, "..", "bin", "started");
  return existsSync(started) ? readFileSync(started, "utf8").trim().split("\n") : [];
}

/**
 * Runs the copy's test.sh with those arguments and the recording tools, and returns its end, its output and what it
 * started.
 * @param {string} root
 * @param {string[]} form the form's word and what follows it
 * @param {string[]} [tools] the tools that are stand-ins; any other is the dev shell's
 */
function runTests(root, form, tools = EVERY_TOOL) {
  const variables = { CTXM_DEVSHELL: "1", CTXM_WITHIN_BUDGET: "1", PATH: pathWithRecordingTools(root, tools) };
  const run = spawnSync("bash", [join(root, "scripts", "test.sh"), ...form], {
    cwd: root,
    encoding: "utf8",
    env: scriptEnvironment(root, variables),
  });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr, started: readStarted(root) };
}

/**
 * A copy that has a web UI: a run that went on to the web UI's tests fails there, for the copy has no packages.
 * @param {string} name
 */
function copyWithWebUi(name) {
  const root = copyScripts(name);
  mkdirSync(join(root, "web"));
  writeFileSync(join(root, "web", "package.json"), "{}\n");
  return root;
}

/**
 * A refusal: exit 1, nothing printed but that one `error:` line, and no tool started.
 * @param {string} line the line after `error: `
 */
function refusedWith(line) {
  return { status: 1, stdout: "", stderr: `error: ${line}\n`, started: [] };
}

// catches: the crate form tests the whole workspace, or goes on to the tests of the scripts and of the web UI.
test("the crate form starts cargo for that crate alone, with cargo's own arguments, and nothing after it", () => {
  const root = copyWithWebUi("focused-tests");
  mkdirSync(join(root, "web", "dist"));
  writeFileSync(join(root, "web", "dist", "index.html"), "");
  const run = runTests(root, ["--crate", "ctxm-core", "--test", "vectors"]);
  const started = ["cargo test --package ctxm-core --test vectors"];
  assert.deepEqual(run, { status: 0, stdout: "", stderr: "", started });
});

// catches: the crate form builds the server without web/dist, and its tests fail on a page that was not served.
test("the crate form without the built web UI runs no test and says to build it first", () => {
  const run = runTests(copyWithWebUi("focused-tests"), ["--crate", "ctxm-server"]);
  const missing = "web/dist is missing: the server's tests need the built web UI";
  assert.deepEqual(run, refusedWith(`${missing}; run scripts/build.sh first; no test was run`));
});

// catches: `--crate` without a name ends in a shell's own message, or is taken for the full run.
test("the crate form without a crate's name is refused and starts nothing", () => {
  const run = runTests(copyScripts("focused-tests"), ["--crate"]);
  const usage = "run scripts/test.sh --crate <crate> [cargo test args]";
  assert.deepEqual(run, refusedWith(`--crate needs a crate's name; ${usage}; no test was run`));
});
