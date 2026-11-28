// What the budget refuses before a run starts (scripts/lib/budget.sh): a budget inside a budget, and a run whose
// holder lacks a part of the budget's code. Each case runs a scratch copy whose steps only leave a mark.
import assert from "node:assert/strict";
import { readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, test } from "node:test";
import { CHECK_STEPS, makeBudgetedScript, startCheck, startScript, writeStep } from "./budgeted-script.mjs";
import { stopWhatIsLeft } from "./processes.mjs";

const COMMAND_NOT_FOUND = 127;

afterEach(stopWhatIsLeft);

/**
 * Replaces every step of the copy's check.sh by one that only writes the mark `ran-<step>`.
 * @param {import("./budgeted-script.mjs").BudgetedScript} script
 */
function markSteps(script) {
  for (const step of CHECK_STEPS) writeStep(script, step, `: >"$MARKS/ran-${step}"`);
}

/**
 * Empties the file of the holder's traps, as a rename or a lost `source` line would.
 * @param {import("./budgeted-script.mjs").BudgetedScript} script
 */
function loseTheTraps(script) {
  writeFileSync(join(script.root, "scripts", "lib", "budget-signals.sh"), "");
}

// catches: a budget starts inside a budget, where an outer stop reaches only the inner holder.
test("check.sh inside another script's budget is refused and runs no step", async () => {
  const script = makeBudgetedScript('"$REPO_ROOT/scripts/check.sh"');
  markSteps(script);
  const holder = startScript(script);
  assert.deepEqual(await holder.ended, { status: 1, signal: null });
  assert.equal(
    (await holder.output).stderr,
    "error: scripts/check.sh cannot run inside another script's budget; run it by itself\n",
  );
  assert.deepEqual(readdirSync(script.marks), []);
});

// catches: a helper of the budget that is missing is passed over, and the script runs without the holder's traps.
test("a script whose holder lacks its traps fails before its body runs", async () => {
  const script = makeBudgetedScript(': >"$MARKS/ran"');
  loseTheTraps(script);
  const holder = startScript(script);
  assert.equal((await holder.ended).status, COMMAND_NOT_FOUND);
  assert.match((await holder.output).stderr, /stop_run_when_signalled: command not found/);
  assert.deepEqual(readdirSync(script.marks), []);
});

// catches: check.sh passes over a missing helper of the budget, and its steps run without the holder's traps.
test("check.sh whose holder lacks its traps fails before a step runs", async () => {
  const script = makeBudgetedScript("");
  markSteps(script);
  loseTheTraps(script);
  const check = startCheck(script);
  const output = await check.output;
  assert.equal((await check.ended).status, COMMAND_NOT_FOUND, output.stdout + output.stderr);
  assert.match(output.stderr, /stop_run_when_signalled: command not found/);
  assert.deepEqual(readdirSync(script.marks), []);
});
