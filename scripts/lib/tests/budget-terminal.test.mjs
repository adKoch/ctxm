// The keys of a terminal reach a budgeted run: the terminal signals only its foreground job, the holder, and the run
// is a process group of its own, so the holder must pass each key on. The terminal is util-linux's `script`
// (terminal.mjs); no real terminal is needed.
import assert from "node:assert/strict";
import { afterEach, test } from "node:test";
import {
  leftAfter,
  makeBudgetedScript,
  membersOfRun,
  processesOfReadyRun,
  stopWhatIsLeft,
  TWO_PROCESSES,
} from "./budgeted-script.mjs";
import { holdsWithin, readProcess } from "./processes.mjs";
import { flakeScript, startOnTerminal } from "./terminal.mjs";

const SUSPEND_WAIT_MS = 3_000;
// The clock is a group of its own; it ends within a second of its holder.
const CLOCK_WAIT_MS = 2_000;
const A_FLAKE_SCRIPT = "/nix/store/rfdvhfbdhrr2ijcm9vnbydbbw329wswq-util-linux-minimal-2.42.3-bin/bin/script";

afterEach(stopWhatIsLeft);

/** Presses the key and waits for the script's end: the run must be gone by then, not only stopped later by its watch. */
async function endByKey(terminal, run, key) {
  terminal.press(key);
  const end = await terminal.ended;
  assert.deepEqual(membersOfRun(run), [], "the run outlived its script");
  assert.deepEqual(await leftAfter(run, CLOCK_WAIT_MS), []);
  return end.status;
}

/** Whether the holder and every process of the run's group are stopped (state T), or none of them is. */
function areSuspended(run, expected) {
  const pids = [run.holder, ...run.processes.filter((process) => process.group === run.group)].map((p) => p.pid);
  return pids.every((pid) => (readProcess(pid)?.state === "T") === expected);
}

// catches: Ctrl-C ends only the holder, the terminal's foreground job, and the run goes on in its own group.
test("Ctrl-C on the terminal stops the run, and the script ends by INT", async () => {
  const script = makeBudgetedScript(TWO_PROCESSES);
  const terminal = startOnTerminal(script);
  const run = await processesOfReadyRun(script);
  assert.equal(await endByKey(terminal, run, "Ctrl-C"), 130);
});

// catches: Ctrl-\ does not reach the run, or the holder (a bash, which ignores QUIT) does not end.
test("Ctrl-\\ on the terminal stops the run, and the script ends with QUIT's code", async () => {
  const script = makeBudgetedScript(TWO_PROCESSES);
  const terminal = startOnTerminal(script);
  const run = await processesOfReadyRun(script);
  assert.equal(await endByKey(terminal, run, "Ctrl-\\"), 131);
});

// catches: Ctrl-Z suspends only the holder and the run goes on, or the run stays suspended when the holder continues.
test("Ctrl-Z on the terminal suspends the run with the script, and both continue together", async () => {
  const script = makeBudgetedScript(TWO_PROCESSES);
  const terminal = startOnTerminal(script);
  const run = await processesOfReadyRun(script);
  terminal.press("Ctrl-Z");
  assert.ok(
    await holdsWithin(() => areSuspended(run, true), SUSPEND_WAIT_MS),
    "the script and its run are not all suspended",
  );
  terminal.continueJob();
  assert.ok(
    await holdsWithin(() => areSuspended(run, false), SUSPEND_WAIT_MS),
    "the script or its run stayed suspended",
  );
  assert.equal(await endByKey(terminal, run, "Ctrl-C"), 130);
});

// catches: the terminal tests start a `script` of the host's, found by name or named by a variable set by hand.
test("a script program that is not the flake's is refused", () => {
  assert.equal(flakeScript({ CTXM_SCRIPT: A_FLAKE_SCRIPT }), A_FLAKE_SCRIPT);
  const refused = [
    undefined,
    "",
    "script",
    "/usr/bin/script",
    A_FLAKE_SCRIPT.replace("-minimal", ""),
    A_FLAKE_SCRIPT.replace("/bin/script", "/bin/setpriv"),
    A_FLAKE_SCRIPT.replace("/bin/script", "/bin/../../../usr/bin/script"),
    A_FLAKE_SCRIPT.toUpperCase(),
    "/nix/store/../../usr/bin/script",
    `/tmp${A_FLAKE_SCRIPT}`,
    `${A_FLAKE_SCRIPT}\n/usr/bin/script`,
  ];
  for (const path of refused) {
    assert.throws(() => flakeScript({ CTXM_SCRIPT: path }), /not the flake's script/, String(path));
  }
});
