// A stop by the number of the run's first process (scripts/lib/budget-group.sh), once the holder has collected that
// process: the kernel may have given its number to another process since, and the stop must not signal that one. The
// other process here is a decoy this file starts, not the holder's child, whose number the stop is given as the run's.
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { join } from "node:path";
import { afterEach, test } from "node:test";
import { holdsWithin, readProcess } from "./processes.mjs";
import { REPO_ROOT } from "./scratch.mjs";

const BUDGET = join(REPO_ROOT, "scripts/lib/budget.sh");
// The stop of a run with no member ends at once; past the grace of 5 s and the KILL, a stop that took the decoy
// for the run has signalled it.
const STOP_WAIT_MS = 8_000;
const STATE_WAIT_MS = 2_000;
/**
 * The decoy of the case that runs, killed by its PID after it.
 * @type {import("node:child_process").ChildProcess | undefined}
 */
let decoy;

afterEach(() => decoy?.kill("SIGKILL"));

/**
 * A process in this test's process group, as the first process is in the holder's before it makes its own.
 * @returns {number} its PID
 */
function startDecoy() {
  decoy = spawn("sleep", ["300"], { stdio: "ignore" });
  return /** @type {number} */ (decoy.pid);
}

/**
 * The holder's stop of a run, then the continue of a Ctrl-Z, with RUN_GROUP set to the decoy's number.
 * @param {number} pid
 */
function stopRunNumbered(pid) {
  const program = `source "$1"; RUN_GROUP=${pid}; stop_run; signal_run CONT`;
  return spawnSync("bash", ["-c", program, "stop", BUDGET], { timeout: STOP_WAIT_MS, killSignal: "SIGKILL" });
}

// catches: a stop takes a stopped process outside the run's group for the run's first process by its number alone,
// and TERMs, KILLs or continues another process that got the number after the first one was collected.
test("a stop leaves alone a stopped process that got the number of the run's first process", async () => {
  const pid = startDecoy();
  /** @type {import("node:child_process").ChildProcess} */ (decoy).kill("SIGSTOP");
  assert.ok(await holdsWithin(() => readProcess(pid)?.state === "T", STATE_WAIT_MS), "the decoy did not stop");
  const stop = stopRunNumbered(pid);
  assert.equal(stop.status, 0, `the stop did not end in time: ${stop.stderr}`);
  assert.equal(readProcess(pid)?.state, "T", "the decoy was signalled");
});

// catches: a stop waits for a running process that got the first process's number to make the run's group, so it
// waits for as long as that process lives.
test("a stop does not wait for a running process that got the number of the run's first process", () => {
  const pid = startDecoy();
  const stop = stopRunNumbered(pid);
  assert.equal(stop.status, 0, `the stop did not end in time: ${stop.stderr}`);
  // The wait above blocks this process, so a decoy that was killed is still uncollected (Z) here.
  assert.notEqual(readProcess(pid)?.state ?? "Z", "Z", "the decoy was signalled");
});
