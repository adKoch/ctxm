// The holder's stop of a budgeted run (scripts/lib/budget.sh): over the budget or on a signal to the holder, every
// process of the run ends before the script does, and the script says and ends as docs/scripts.md has it.
import assert from "node:assert/strict";
import { readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { afterEach, test } from "node:test";
import {
  CHECK_STEPS,
  DEAF_TO_TERM,
  leftAfter,
  makeBudgetedScript,
  membersOfRun,
  processesOfReadyRun,
  startCheck,
  startScript,
  TWO_PROCESSES,
  writeStep,
} from "./budgeted-script.mjs";
import { holdsWithin, stopWhatIsLeft } from "./processes.mjs";

// Writes what /proc says of a tool the body starts (bash itself always ignores QUIT): its line `SigIgn:` is the mask
// of the signals it ignores, in hexadecimal, signal n at bit n - 1.
const STATUS_OF_A_TOOL = 'cat /proc/self/status >"$MARKS/status"';
const SIGNAL_NUMBERS = { INT: 2, QUIT: 3, TTIN: 21, TTOU: 22 };
const [DEAF_STEP, STAYING_STEP, ...QUICK_STEPS] = CHECK_STEPS;
const GRACE_MS = 5_000;
// The deaf step's budget and grace, the staying step's budget, and a margin.
const NEXT_STEP_WAIT_MS = 15_000;
// The clock is a group of its own; it ends within a second of its holder.
const CLOCK_WAIT_MS = 2_000;

afterEach(stopWhatIsLeft);

/** A copy whose check.sh has a first step that ignores TERM, a second that stays, and others that end at once. */
function makeCheckWithDeafStep() {
  const script = makeBudgetedScript("");
  for (const step of QUICK_STEPS) writeStep(script, step, "");
  writeStep(script, STAYING_STEP, "sleep 300");
  writeStep(script, DEAF_STEP, DEAF_TO_TERM);
  return script;
}

// catches: a stop over the budget leaves a process of the run going, or its line or exit code changes.
test("a script over its budget is stopped with all it started, says so in one line and exits 1", async () => {
  const script = makeBudgetedScript(TWO_PROCESSES);
  const holder = startScript(script, { CTXM_BUDGET_SECONDS: "3" });
  const run = await processesOfReadyRun(script);
  const end = await holder.ended;
  assert.deepEqual(membersOfRun(run), [], "the run outlived its script");
  assert.deepEqual(end, { status: 1, signal: null });
  assert.equal(
    (await holder.output).stderr,
    "error: scripts/fake.sh stopped: over its budget of 3s (set by CTXM_BUDGET_SECONDS)\n",
  );
  assert.deepEqual(await leftAfter(run, CLOCK_WAIT_MS), []);
});

// catches: a TERM to the script ends only the holder, and the run goes on until its watch looks.
test("a TERM to the script stops the run, then ends the script by TERM", async () => {
  const script = makeBudgetedScript(TWO_PROCESSES);
  const holder = startScript(script);
  const run = await processesOfReadyRun(script);
  process.kill(holder.pid, "SIGTERM");
  const end = await holder.ended;
  assert.deepEqual(membersOfRun(run), [], "the run outlived its script");
  assert.deepEqual(end, { status: null, signal: "SIGTERM" });
  assert.deepEqual(await leftAfter(run, CLOCK_WAIT_MS), []);
});

// catches: a process that ignores the stop's TERM is left going while its holder lives on, or gets no grace.
test("a step that ignores its stop is killed when the grace is over, before check.sh goes on", async () => {
  const script = makeCheckWithDeafStep();
  const check = startCheck(script, { CTXM_STEP_BUDGET_SECONDS: "1" });
  const run = await processesOfReadyRun(script);
  // The body was ready before its budget of 1 s ended; the time of its mark does not wait for the look above.
  const readyAt = statSync(join(script.marks, "ready")).mtimeMs;
  /** @param {string} step */
  const reported = (step) => new RegExp(`^${step} `, "m").test(check.printed.stdout);
  assert.ok(await holdsWithin(() => reported(DEAF_STEP), NEXT_STEP_WAIT_MS), check.printed.stdout);
  assert.ok(Date.now() - readyAt >= GRACE_MS, "the step was killed before its grace of 5 s was over");
  // The next step's line comes a second later, with check.sh still running: only the holder can have killed by now.
  assert.ok(await holdsWithin(() => reported(STAYING_STEP), NEXT_STEP_WAIT_MS), check.printed.stdout);
  assert.deepEqual(membersOfRun(run), [], "the step outlived its stop");
  assert.deepEqual(await check.ended, { status: 1, signal: null });
});

/** Runs a tool in a budgeted run and returns which of SIGNAL_NUMBERS it ignores. */
async function signalsIgnoredInRun() {
  const script = makeBudgetedScript(STATUS_OF_A_TOOL);
  const end = await startScript(script).ended;
  assert.deepEqual(end, { status: 0, signal: null });
  const status = readFileSync(join(script.marks, "status"), "utf8");
  const mask = BigInt(`0x${/^SigIgn:\s*([0-9a-f]+)$/m.exec(status)?.[1]}`);
  return Object.keys(SIGNAL_NUMBERS).filter(
    (name) => (mask >> BigInt(SIGNAL_NUMBERS[/** @type {keyof typeof SIGNAL_NUMBERS} */ (name)] - 1)) & 1n,
  );
}

// catches: a run starts with INT ignored, as bash starts a background command: Ctrl-C handling in a tool does nothing.
test("a run starts with INT and QUIT at their defaults", async () => {
  const ignored = await signalsIgnoredInRun();
  assert.deepEqual(
    ignored.filter((name) => name === "INT" || name === "QUIT"),
    [],
  );
});

// catches: a run that writes to the terminal, or sets it, is stopped by it (TTOU, TTIN), and the script hangs.
test("a run starts with the terminal's stops ignored", async () => {
  const ignored = await signalsIgnoredInRun();
  assert.deepEqual(
    ignored.filter((name) => name === "TTIN" || name === "TTOU"),
    ["TTIN", "TTOU"],
  );
});

// catches: a script's own exit code is lost on the way through the holder.
test("a script ends with its body's exit code", async () => {
  const seven = startScript(makeBudgetedScript("exit 7"));
  assert.deepEqual(await seven.ended, { status: 7, signal: null });
  assert.equal((await seven.output).stderr, "");
});

// catches: a script's own 124, the code of a budget stop, reads as one: the caller sees a stop that did not happen.
test("a script whose body ends with 124 ends with 1, and no stop line", async () => {
  const marked = startScript(makeBudgetedScript("exit 124"));
  assert.deepEqual(await marked.ended, { status: 1, signal: null });
  assert.equal((await marked.output).stderr, "");
});
