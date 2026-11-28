// What the scripts' tests read of the host's processes, from /proc: whether one still runs, its group, what it
// started. A test stops only what it started: a process is known by its PID and its start time, so a PID given to
// another process meanwhile is never taken for it, and a process group by its leader, so a group is stopped only
// while that very leader still runs.
import { readdirSync, readFileSync } from "node:fs";
import { setTimeout as pause } from "node:timers/promises";

const POLL_MS = 50;
/** The processes the cases of the calling file started, and the leaders of their process groups, for stopWhatIsLeft. */
const started = { processes: /** @type {Process[]} */ ([]), leaders: /** @type {Process[]} */ ([]) };
// The fields of /proc/<pid>/stat after the command's name, counted from 0.
const STATE = 0;
const PARENT = 1;
const GROUP = 2;
const START_TIME = 19;

/**
 * @typedef {{ pid: number, state: string, parent: number, group: number, startTime: string }} Process `state` as
 *   /proc gives it: `T` stopped, `Z` ended and not collected yet
 */

/** @param {number} pid @returns {Process | undefined} the process, or nothing when no such process is there */
export function readProcess(pid) {
  let stat;
  try {
    stat = readFileSync(`/proc/${pid}/stat`, "utf8");
  } catch {
    return undefined;
  }
  // The command's name, in brackets, may hold spaces and brackets: the fields are counted from the last bracket.
  const fields = stat.slice(stat.lastIndexOf(") ") + 2).split(" ");
  return {
    pid,
    state: fields[STATE],
    parent: Number(fields[PARENT]),
    group: Number(fields[GROUP]),
    startTime: fields[START_TIME],
  };
}

/** Every process that runs: one that ended and waits to be collected (a zombie) does not. @returns {Process[]} */
export function runningProcesses() {
  return /** @type {Process[]} */ (
    readdirSync("/proc")
      .filter((name) => /^[0-9]+$/.test(name))
      .map((name) => readProcess(Number(name)))
      .filter((process) => process !== undefined && process.state !== "Z")
  );
}

/** Whether that very process still runs. @param {Process} process */
export function stillRuns(process) {
  const now = readProcess(process.pid);
  return now !== undefined && now.state !== "Z" && now.startTime === process.startTime;
}

/** @param {number} group @returns {Process[]} the running processes of that process group */
export function membersOf(group) {
  return runningProcesses().filter((process) => process.group === group);
}

/** @param {number} ancestor a PID @returns {Process[]} the running processes it started, directly or not */
export function descendantsOf(ancestor) {
  const processes = runningProcesses();
  const found = new Map();
  /** @param {number} pid */
  const isFound = (pid) => pid === ancestor || found.has(pid);
  for (let before = -1; before !== found.size; ) {
    before = found.size;
    for (const process of processes) if (isFound(process.parent)) found.set(process.pid, process);
  }
  return [...found.values()];
}

/**
 * Waits until the condition holds.
 * @param {() => boolean} condition @param {number} milliseconds how long at most
 * @returns {Promise<boolean>} whether it held in time
 */
export async function holdsWithin(condition, milliseconds) {
  const deadline = Date.now() + milliseconds;
  while (!condition()) {
    if (Date.now() > deadline) return false;
    await pause(POLL_MS);
  }
  return true;
}

/** Kills (KILL) the ones that still run, each by its PID. @param {Iterable<Process>} processes */
export function killStillRunning(processes) {
  for (const process of processes) {
    if (!stillRuns(process)) continue;
    try {
      globalThis.process.kill(process.pid, "SIGKILL");
    } catch {
      // It ended between the look and the kill.
    }
  }
}

/**
 * Notes processes a case started, and processes that lead (or will lead) a group whose members it started, for
 * stopWhatIsLeft. A process that is not there (undefined) is passed over.
 * @param {(Process | undefined)[]} processes @param {Process[]} [leaders]
 */
export function rememberStarted(processes, leaders = []) {
  started.processes.push(...processes.filter((process) => process !== undefined));
  started.leaders.push(...leaders);
}

/** Kills, each by its PID, what the cases started and left running; for `afterEach`, so a failed case leaves nothing. */
export function stopWhatIsLeft() {
  const groups = started.leaders.filter(stillRuns).flatMap((leader) => membersOf(leader.pid));
  killStillRunning([...started.processes, ...groups]);
  started.processes.length = 0;
  started.leaders.length = 0;
}
