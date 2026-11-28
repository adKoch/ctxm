// The processes of this host as /proc shows them, and a synchronous wait for one to end: a stop runs at exit too,
// where nothing asynchronous runs. Signals go by PID only (.claude/rules/ctxm-project.md rule 4).

import { readdirSync, readFileSync } from "node:fs";

const POLL_MS = 20;

/** @returns {{ pid: number, args: string[] }[]} every process whose arguments this user may read */
export function runningProcesses() {
  return readdirSync("/proc")
    .filter((entry) => /^\d+$/.test(entry))
    .map((entry) => ({ pid: Number(entry), args: argumentsOf(entry) }));
}

/** @param {number | string} pid a process number, or the name of its folder in /proc */
function argumentsOf(pid) {
  try {
    return readFileSync(`/proc/${pid}/cmdline`, "utf8").split("\0");
  } catch {
    return [];
  }
}

/**
 * Sends the signal to the PID; one that ended between the listing and the signal is no error.
 * @param {number} pid
 * @param {NodeJS.Signals} signal
 */
export function killIfAlive(pid, signal) {
  try {
    process.kill(pid, signal);
  } catch {
    // it ended between the listing and the signal
  }
}

/**
 * Whether a child this process started has ended: its PID is gone, or only its exit status is left (a zombie, which
 * holds no listener and no file). Node reaps the child only once its event loop runs again.
 * @param {import("node:child_process").ChildProcess} child
 */
export function hasEnded(child) {
  if (child.exitCode !== null || child.signalCode !== null) return true;
  try {
    return readFileSync(`/proc/${child.pid}/stat`, "utf8")
      .replace(/^.*\) /s, "")
      .startsWith("Z");
  } catch {
    return true;
  }
}

/**
 * Asks again every few milliseconds until the answer is true or the time is up; blocks the thread meanwhile.
 * @param {() => boolean} answer @param {number} milliseconds @returns {boolean} the last answer
 */
export function waitSynchronouslyFor(answer, milliseconds) {
  for (let waited = 0; waited < milliseconds; waited += POLL_MS) {
    if (answer()) return true;
    pause(POLL_MS);
  }
  return answer();
}

/**
 * Blocks the thread for the time: inside an exit handler no other wait runs.
 * @param {number} milliseconds
 */
export function pause(milliseconds) {
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, milliseconds);
}
