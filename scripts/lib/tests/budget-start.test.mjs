// A stop that comes as a run starts (scripts/lib/budget-group.sh): `timeout 0` has not made the run's process group
// yet, so a stop that only signals the group finds nothing and returns, and the run starts after it, with nothing
// left to stop it while its holder lives. The stand-in timeout (standins/) starts the run of check.sh's first step
// two seconds late, as a slow machine would; the step's budget is one second.
import assert from "node:assert/strict";
import { afterEach, test } from "node:test";
import {
  CHECK_STEPS,
  makeBudgetedScript,
  pathWithStandIns,
  readMarkedPids,
  rememberStarted,
  startCheck,
  stopWhatIsLeft,
  writeStep,
} from "./budgeted-script.mjs";
import { descendantsOf, holdsWithin, membersOf, readProcess, stillRuns } from "./processes.mjs";

const [LATE_STEP, ...QUICK_STEPS] = CHECK_STEPS;
const START_WAIT_MS = 5_000;
const CLOCK_WAIT_MS = 2_000;

afterEach(stopWhatIsLeft);

/** A copy whose check.sh has a first step that says its PID and stays, and other steps that end at once. */
function makeCheckWithLateStep() {
  const script = makeBudgetedScript("");
  for (const step of QUICK_STEPS) writeStep(script, step, "");
  writeStep(script, LATE_STEP, 'echo $$ >>"$MARKS/pids"\nsleep 300');
  return script;
}

/**
 * The clock and the late run of the first step, once check.sh started them. The run is the stand-in timeout, still
 * in check.sh's group; its PID numbers the group it will lead.
 */
async function processesOfLateStep(check) {
  await holdsWithin(() => descendantsOf(check.pid).length >= 2, START_WAIT_MS);
  const processes = descendantsOf(check.pid);
  rememberStarted(
    processes,
    processes.map((process) => process.pid),
  );
  return processes;
}

/** What is left of the late step: its body, the processes found at its start, and whatever is in a group they lead. */
function leftOf(lateStep, script) {
  const body = readMarkedPids(script).filter((pid) => (readProcess(pid)?.state ?? "Z") !== "Z");
  const found = [...lateStep.filter(stillRuns), ...lateStep.flatMap((process) => membersOf(process.pid))];
  return [...body, ...found.map((process) => process.pid)];
}

// catches: a stop issued before the run's group exists finds nothing; the run starts after it and is never stopped.
test("a step whose budget ends before its run has a process group is stopped once it has one", async () => {
  const script = makeCheckWithLateStep();
  const check = startCheck(script, { PATH: pathWithStandIns(), CTXM_STEP_BUDGET_SECONDS: "1" });
  const lateStep = await processesOfLateStep(check);
  const output = await check.output;
  assert.deepEqual(await check.ended, { status: 1, signal: null }, output.stdout + output.stderr);
  assert.match(output.stdout, /^build +STOPPED /m);
  await holdsWithin(() => leftOf(lateStep, script).length === 0, CLOCK_WAIT_MS);
  assert.deepEqual(leftOf(lateStep, script), []);
});
