// A stop or a key that comes as a run starts (scripts/lib/budget-group.sh): `timeout 0` has not made the run's
// process group yet, so a stop that only signals the group finds nothing and returns, and the run starts after it,
// with nothing left to stop it while its holder lives. A Ctrl-Z there stops the run's first process with its holder,
// still in the holder's group, and it never makes the group while stopped. The stand-in timeout (standins/) starts
// the run of the script LATE_RUN names two seconds late, as a slow machine would.
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, test } from "node:test";
import {
  CHECK_STEPS,
  leftAfter,
  makeBudgetedScript,
  pathWithStandIns,
  processesOfReadyRun,
  readMarkedPids,
  startCheck,
  TWO_PROCESSES,
  writeStep,
} from "./budgeted-script.mjs";
import {
  descendantsOf,
  holdsWithin,
  membersOf,
  readProcess,
  rememberStarted,
  stillRuns,
  stopWhatIsLeft,
} from "./processes.mjs";
import { startOnTerminal } from "./terminal.mjs";

/** @typedef {import("./processes.mjs").Process} Process */

const [LATE_STEP, ...QUICK_STEPS] = CHECK_STEPS;
const START_WAIT_MS = 5_000;
const SUSPEND_WAIT_MS = 3_000;
const CLOCK_WAIT_MS = 2_000;
// The budget of 3 s, the grace of 5 s, and the time the terminal and the scripts take.
const OVER_BUDGET_WAIT_MS = 12_000;
const LATE_SCRIPT = { PATH: pathWithStandIns(), LATE_RUN: "fake" };

afterEach(stopWhatIsLeft);

/** A copy whose check.sh has a first step that says its PID and stays, and other steps that end at once. */
function makeCheckWithLateStep() {
  const script = makeBudgetedScript("");
  for (const step of QUICK_STEPS) writeStep(script, step, "");
  writeStep(script, LATE_STEP, 'echo $$ >>"$MARKS/pids"\nsleep 300');
  return script;
}

/**
 * The processes the started script has once the stand-in holds its late run back: the holder, the clock, and the
 * late run, which is the stand-in, still in the holder's group, whose PID numbers the group it will lead.
 * @param {import("./budgeted-script.mjs").BudgetedScript} script @param {number} ancestor the PID that started it
 */
async function processesOfLateRun(script, ancestor) {
  const late = join(script.marks, "late");
  // The stand-in creates the file before it writes its PID in it, so the file is read once it holds a number.
  const pidWritten = () => existsSync(late) && readFileSync(late, "utf8").endsWith("\n");
  assert.ok(await holdsWithin(pidWritten, START_WAIT_MS), "the late run did not start");
  const run = /** @type {Process} */ (readProcess(Number(readFileSync(late, "utf8"))));
  const holder = /** @type {Process} */ (readProcess(run.parent));
  const processes = descendantsOf(ancestor);
  // The clock, the holder's other child, leads a group too.
  rememberStarted(
    processes,
    processes.filter((process) => process.parent === holder.pid),
  );
  return { holder, run, processes };
}

/**
 * What is left of the late run: its body, the processes found at its start, and whatever is in a group they lead.
 * @param {{ processes: Process[] }} lateRun
 * @param {import("./budgeted-script.mjs").BudgetedScript} script
 */
function leftOf(lateRun, script) {
  const body = readMarkedPids(script).filter((pid) => (readProcess(pid)?.state ?? "Z") !== "Z");
  const found = [...lateRun.processes.filter(stillRuns), ...lateRun.processes.flatMap((p) => membersOf(p.pid))];
  return [...body, ...found.map((process) => process.pid)];
}

// catches: a stop issued before the run's group exists finds nothing; the run starts after it and is never stopped.
test("a step whose budget ends before its run has a process group is stopped once it has one", async () => {
  const script = makeCheckWithLateStep();
  const check = startCheck(script, { PATH: pathWithStandIns(), LATE_RUN: LATE_STEP, CTXM_STEP_BUDGET_SECONDS: "1" });
  const lateRun = await processesOfLateRun(script, check.pid);
  const output = await check.output;
  assert.deepEqual(await check.ended, { status: 1, signal: null }, output.stdout + output.stderr);
  assert.match(output.stdout, /^build +STOPPED /m);
  await holdsWithin(() => leftOf(lateRun, script).length === 0, CLOCK_WAIT_MS);
  assert.deepEqual(leftOf(lateRun, script), []);
});

// catches: a Ctrl-Z as a run starts stops its first process in the holder's group, and the holder waits for good
// for that process to make its group instead of suspending.
test("Ctrl-Z as a run starts suspends the script, and the run goes on once the script is continued", async () => {
  const script = makeBudgetedScript(TWO_PROCESSES);
  const terminal = startOnTerminal(script, LATE_SCRIPT);
  const { holder } = await processesOfLateRun(script, terminal.pid);
  terminal.press("Ctrl-Z");
  const suspended = await holdsWithin(() => readProcess(holder.pid)?.state === "T", SUSPEND_WAIT_MS);
  assert.ok(suspended, "the script did not suspend");
  terminal.continueJob();
  const run = await processesOfReadyRun(script);
  terminal.press("Ctrl-C");
  assert.equal((await terminal.ended).status, 130);
  assert.deepEqual(await leftAfter(run, CLOCK_WAIT_MS), []);
});

// catches: a Ctrl-C as a run starts finds no group to stop, and the run starts after the script has ended.
test("Ctrl-C as a run starts ends the script by INT, and the run ends with it", async () => {
  const script = makeBudgetedScript(TWO_PROCESSES);
  const terminal = startOnTerminal(script, LATE_SCRIPT);
  const lateRun = await processesOfLateRun(script, terminal.pid);
  terminal.press("Ctrl-C");
  assert.equal((await terminal.ended).status, 130);
  // The late run ignores the terminal's hang-up (standins/timeout), so one that outlived the script is still here.
  const outlived = [lateRun.run].filter(stillRuns).concat(membersOf(lateRun.run.pid));
  assert.deepEqual(outlived, [], "the run outlived its script");
  await holdsWithin(() => leftOf(lateRun, script).length === 0, CLOCK_WAIT_MS);
  assert.deepEqual(leftOf(lateRun, script), []);
});

// catches: a holder continued alone (`kill -CONT`) after a Ctrl-Z in the start window leaves the run's first process
// stopped, in the holder's group, with no group to signal: the holder waits for it past its budget and prints no stop
// line.
test("a holder continued alone after a Ctrl-Z as a run starts still ends within its budget, with its stop line", async () => {
  const script = makeBudgetedScript(TWO_PROCESSES);
  const terminal = startOnTerminal(script, { ...LATE_SCRIPT, CTXM_BUDGET_SECONDS: "3" });
  const { holder, run } = await processesOfLateRun(script, terminal.pid);
  terminal.press("Ctrl-Z");
  assert.ok(await holdsWithin(() => readProcess(holder.pid)?.state === "T", SUSPEND_WAIT_MS), "no suspend");
  process.kill(holder.pid, "SIGCONT");
  const stopped = () => /stopped: over its budget of 3s/.test(terminal.printed.stdout + terminal.printed.stderr);
  assert.ok(await holdsWithin(stopped, OVER_BUDGET_WAIT_MS), "the script printed no stop line within its budget");
  await holdsWithin(() => ![run].some(stillRuns) && membersOf(run.pid).length === 0, CLOCK_WAIT_MS);
  assert.deepEqual([run].filter(stillRuns).concat(membersOf(run.pid)), [], "the run outlived its script");
  terminal.continueJob();
});
