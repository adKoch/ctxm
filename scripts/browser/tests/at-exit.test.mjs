// The stops of lib/at-exit.mjs, run in a Node process of their own, as the module stops things at that process's
// exit. Each stop writes a mark when it finishes, so the test sees which ran.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, test } from "node:test";

const AT_EXIT = new URL("../lib/at-exit.mjs", import.meta.url).href;
/** @type {string} */
let marks;

beforeEach(() => {
  marks = mkdtempSync(join(tmpdir(), "browser-at-exit-test-"));
});

afterEach(() => rmSync(marks, { recursive: true, force: true }));

/**
 * Runs the script after the import of at-exit.mjs with `mark(name)`, and `failing(times)`: a function that throws
 * the first `times` calls.
 * @param {string} script
 * @returns {{ status: number | null, errors: string[], marked: string[] }}
 */
function runWithStops(script) {
  const program = `import { stoppedAtExit, finishStops } from ${JSON.stringify(AT_EXIT)};
import { writeFileSync } from "node:fs";
const mark = (name) => writeFileSync(${JSON.stringify(marks)} + "/" + name, "");
const failing = (times) => { let calls = 0; return () => { calls += 1; if (calls <= times) throw new Error("busy, call " + calls); }; };
${script}`;
  const run = spawnSync(process.execPath, ["--input-type=module", "-e", program], { encoding: "utf8" });
  const errors = run.stderr.split("\n").filter((line) => line.startsWith("error: "));
  return { status: run.status, errors, marked: readdirSync(marks).sort() };
}

// catches: one stop that throws ends the loop, so the stops after it never run.
test("every stop runs when one before it throws, and the one that cannot finish is said once", () => {
  const { errors, marked } = runWithStops(`
const stopA = stoppedAtExit("A", failing(99));
const stopB = stoppedAtExit("B", () => mark("B"));
stopA();
stopB();
console.error("finished " + finishStops());`);
  assert.deepEqual(marked, ["B"]);
  assert.deepEqual(errors, ["error: could not stop A: busy, call 2"]);
});

// catches: a stop that threw is forgotten, so nothing tries it again at exit.
test("a stop that threw is tried again at exit, and says nothing when the retry ends it", () => {
  const { status, errors, marked } = runWithStops(`
const stopA = stoppedAtExit("A", () => { busyOnce(); mark("A"); });
function busyOnce() { if (!globalThis.called) { globalThis.called = true; throw new Error("busy"); } }
stopA();
process.exit(0);`);
  assert.equal(status, 0);
  assert.deepEqual(marked, ["A"]);
  assert.deepEqual(errors, []);
});

// catches: a stop never called (the check ended by an error or a signal) is left running at exit.
test("a stop never called runs at exit", () => {
  const { marked } = runWithStops(`stoppedAtExit("A", () => mark("A")); process.exit(1);`);
  assert.deepEqual(marked, ["A"]);
});
