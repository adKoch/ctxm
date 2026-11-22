// A budgeted run whose holder is killed (KILL, or a kill of the holder's process group, as a command runner does):
// no holder is left to stop the run, so the watch inside the run's group (scripts/lib/budget-run.sh) must.
import assert from "node:assert/strict";
import { afterEach, test } from "node:test";
import {
  leftAfter,
  makeBudgetedScript,
  processesOfReadyRun,
  startScript,
  TWO_PROCESSES,
} from "./budgeted-script.mjs";
import { stopWhatIsLeft } from "./processes.mjs";

// A run that ignores TERM and sends its own group a TERM twice a second, as a member that answers TERM with a
// `kill 0` does, only more slowly.
const TERM_FLOOD = [
  "trap '' TERM",
  'echo $$ >>"$MARKS/pids"',
  ': >"$MARKS/ready"',
  "while :; do kill -TERM 0; sleep 0.5; done",
].join("\n");
// The watch looks once a second, then the run ends on its TERM.
const WATCH_STOP_MS = 3_000;
// The watch's look, its grace of 5 to 6 s, its kill.
const WATCH_KILL_MS = 9_000;

afterEach(stopWhatIsLeft);

// catches: a kill of the holder leaves the run going.
test("a run whose holder is killed is stopped by its watch", async () => {
  const script = makeBudgetedScript(TWO_PROCESSES);
  const holder = startScript(script);
  const run = await processesOfReadyRun(script);
  process.kill(holder.pid, "SIGKILL");
  assert.deepEqual(await leftAfter(run, WATCH_STOP_MS), []);
});

// catches: TERMs repeated inside the run put the watch's kill off for good, and the run outlives its killed holder.
test("a run that floods itself with TERM is killed after the grace once its holder was killed", async () => {
  const script = makeBudgetedScript(TERM_FLOOD);
  const holder = startScript(script);
  const run = await processesOfReadyRun(script);
  process.kill(holder.pid, "SIGKILL");
  assert.deepEqual(await leftAfter(run, WATCH_KILL_MS), []);
});
