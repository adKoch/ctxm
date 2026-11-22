// A budgeted script for the budget's tests: a scratch copy of scripts/ with one more script, which starts as every
// script does and then runs the body the test gives it. The body says what it did in $MARKS, a folder of the test's:
// its PIDs, one per line, in $MARKS/pids, and the empty file $MARKS/ready once the test may go on.
// The test's own budget (scripts/test.sh) is not passed on, so the copy takes a budget of its own. Its run is a
// process group outside the test's: the copy's holder stops it, and afterEach(stopWhatIsLeft) what a failed case left.
import { spawn } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { descendantsOf, holdsWithin, killStillRunning, membersOf, readProcess, stillRuns } from "./processes.mjs";
import { copyScripts, scriptEnvironment } from "./scratch.mjs";

/** A body of two processes that end on TERM: the body itself and a child of it. */
export const TWO_PROCESSES = [
  'echo $$ >>"$MARKS/pids"',
  "sleep 300 &",
  'echo $! >>"$MARKS/pids"',
  ': >"$MARKS/ready"',
  "wait",
].join("\n");
/** The steps of check.sh, in its order. */
export const CHECK_STEPS = ["build", "lint", "test", "check-wiki", "check-api", "check-notices", "check-default-shell"];

const ENTRY_LINES = [
  "#!/usr/bin/env bash",
  // biome-ignore lint/suspicious/noTemplateCurlyInString: bash expands it
  'source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"',
  'ensure_devshell "$@"',
  'ensure_budget "$@"',
];
const STANDINS = fileURLToPath(new URL("./standins", import.meta.url));
const READY_WAIT_MS = 10_000;
// No case's script runs this long: one that has not ended by then fails its case instead of holding the test run.
const END_WAIT_MS = 20_000;
const NOT_ENDED = { status: null, signal: "none: the script has not ended" };
/** The processes and process groups the cases of the calling file started, for stopWhatIsLeft. */
const started = { processes: /** @type {Process[]} */ ([]), groups: /** @type {Set<number>} */ (new Set()) };

/**
 * @typedef {import("./processes.mjs").Process} Process
 * @typedef {{ root: string, path: string, marks: string }} BudgetedScript the copy's root, the script in it, and
 *   the folder its body writes marks in
 * @typedef {{ stdout: string, stderr: string }} Output
 * @typedef {{ pid: number, printed: Output, ended: Promise<{ status: number | null, signal: string | null }>,
 *   output: Promise<Output> }} Holder the first process of a started script. `ended` gives how that process ended,
 *   whatever it started and left; `output` its whole output, once nothing it started holds that open; `printed`
 *   what came so far. A script still running after END_WAIT_MS gives NOT_ENDED and what it printed until then.
 * @typedef {{ holder: Process, group: number, processes: Process[] }} RunProcesses the holder, the run's process
 *   group, and every process the script had started when its body was ready
 */

/**
 * Makes a scratch copy of scripts/ with `scripts/<name>.sh` in it: the entry lines of every script, then the body.
 * @param {string} body bash, run inside the budget @param {string} [name]
 * @returns {BudgetedScript}
 */
export function makeBudgetedScript(body, name = "fake") {
  const root = copyScripts(name);
  const marks = join(root, "..", "marks");
  mkdirSync(marks);
  const script = { root, marks, path: join(root, "scripts", `${name}.sh`) };
  writeStep(script, name, body);
  return script;
}

/**
 * Writes `scripts/<name>.sh` into the script's copy, over the copied one of that name: the entry lines, then the
 * body. So a step of the copy's check.sh does only what the case says.
 * @param {BudgetedScript} script @param {string} name @param {string} body
 */
export function writeStep(script, name, body) {
  const path = join(script.root, "scripts", `${name}.sh`);
  writeFileSync(path, `${[...ENTRY_LINES, body].join("\n")}\n`);
  chmodSync(path, 0o755);
}

/**
 * The variables a script of the copy starts with: inside the dev shell, unless the case says otherwise.
 * @param {BudgetedScript} script @param {Record<string, string>} more
 */
export function budgetedEnvironment(script, more = {}) {
  return scriptEnvironment(script.root, { CTXM_DEVSHELL: "1", MARKS: script.marks, ...more });
}

/** A PATH with the stand-in tools of standins/ first. */
export function pathWithStandIns() {
  return `${STANDINS}:${process.env.PATH ?? ""}`;
}

/**
 * Starts the script from the copy's root, in the background.
 * @param {BudgetedScript} script @param {Record<string, string>} [variables] added to its environment
 * @returns {Holder}
 */
export function startScript(script, variables = {}) {
  return startInCopy(script, script.path, variables);
}

/**
 * Starts the copy's check.sh, in the background.
 * @param {BudgetedScript} script @param {Record<string, string>} [variables] added to its environment
 * @returns {Holder}
 */
export function startCheck(script, variables = {}) {
  return startInCopy(script, join(script.root, "scripts", "check.sh"), variables);
}

function startInCopy(script, path, variables) {
  const child = spawn("bash", [path], {
    cwd: script.root,
    env: budgetedEnvironment(script, variables),
    stdio: ["ignore", "pipe", "pipe"],
  });
  return holderOf(child);
}

/** Collects the child's output and end. @param {import("node:child_process").ChildProcess} child @returns {Holder} */
export function holderOf(child) {
  const printed = { stdout: "", stderr: "" };
  child.stdout?.setEncoding("utf8").on("data", (text) => {
    printed.stdout += text;
  });
  child.stderr?.setEncoding("utf8").on("data", (text) => {
    printed.stderr += text;
  });
  const exited = new Promise((resolve) => child.on("exit", (status, signal) => resolve({ status, signal })));
  const closed = new Promise((resolve) => child.on("close", () => resolve(printed)));
  const pid = /** @type {number} */ (child.pid);
  started.processes.push(/** @type {Process} */ (readProcess(pid)));
  return { pid, printed, ended: withinEndWait(exited, NOT_ENDED), output: withinEndWait(closed, printed) };
}

/** The promise's value, or the fallback after END_WAIT_MS; the timer keeps no finished test's process waiting. */
function withinEndWait(promise, fallback) {
  return Promise.race([promise, pause(END_WAIT_MS, fallback, { ref: false })]);
}

/**
 * Waits until the body wrote $MARKS/ready, then looks up what the script started.
 * @param {BudgetedScript} script @returns {Promise<RunProcesses>}
 */
export async function processesOfReadyRun(script) {
  if (!(await holdsWithin(() => existsSync(join(script.marks, "ready")), READY_WAIT_MS))) {
    throw new Error(`the body of ${script.path} did not get ready`);
  }
  // The run's group is led by `timeout 0`, a child of the holder.
  const group = /** @type {Process} */ (readProcess(readMarkedPids(script)[0])).group;
  const holder = /** @type {Process} */ (readProcess(/** @type {Process} */ (readProcess(group)).parent));
  // The watch is in the group and no child of the holder; the clock is a child of the holder outside the group.
  const processes = [...membersOf(group), ...descendantsOf(holder.pid).filter((process) => process.group !== group)];
  rememberStarted([holder, ...processes], [group]);
  return { holder, group, processes };
}

/**
 * Notes processes a case started, and process groups whose members it started, for stopWhatIsLeft.
 * @param {Process[]} processes @param {number[]} [groups]
 */
export function rememberStarted(processes, groups = []) {
  started.processes.push(...processes);
  for (const group of groups) started.groups.add(group);
}

/** The PIDs the body wrote to $MARKS/pids; none before it wrote. @param {BudgetedScript} script @returns {number[]} */
export function readMarkedPids(script) {
  const marks = join(script.marks, "pids");
  return existsSync(marks) ? readFileSync(marks, "utf8").trim().split("\n").map(Number) : [];
}

/** The PIDs in the run's process group now: none once a stop is whole. @param {RunProcesses} run */
export function membersOfRun(run) {
  return membersOf(run.group).map((process) => process.pid);
}

/**
 * Waits until nothing of the run is left. @param {RunProcesses} run @param {number} milliseconds how long at most
 * @returns {Promise<number[]>} the PIDs still running after that time: none when the stop was whole
 */
export async function leftAfter(run, milliseconds) {
  await holdsWithin(() => stillRunning(run).length === 0, milliseconds);
  return stillRunning(run);
}

/** The run's processes that still run: the ones found when it was ready, and whatever is in its group now. */
function stillRunning(run) {
  const pids = [...run.processes.filter(stillRuns), ...membersOf(run.group)].map((process) => process.pid);
  return [...new Set(pids)];
}

/** Kills, each by its PID, what the cases started and left running; for `afterEach`, so a failed case leaves nothing. */
export function stopWhatIsLeft() {
  killStillRunning([...started.processes, ...[...started.groups].flatMap(membersOf)]);
  started.processes.length = 0;
  started.groups.clear();
}
