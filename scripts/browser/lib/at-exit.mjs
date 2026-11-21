// What the check started is stopped when it ends, however it ends: by itself, by an error, or by a signal that
// check.mjs turns into an exit. Each port hands its stop here; nothing is ever stopped by name.
// Every stop is tried even when another one throws. A stop that throws says so in one line and stays registered,
// so the exit tries it again and the check cannot end as passed while something of it may still run.

import { printError } from "./terminal.mjs";

/** @type {Set<{ what: string, stop: () => void }>} the stops not yet finished */
const unfinished = new Set();
process.once("exit", () => {
  for (const entry of unfinished) stopNow(entry);
});

/**
 * @param {string} what the thing the stop ends, for the line that says it could not
 * @param {() => void} stop synchronous, and safe to call when the thing has already ended; throws when it could not
 *   finish
 * @returns {() => void} stops now; it never throws, a stop that cannot finish is reported and tried again at exit
 */
export function stoppedAtExit(what, stop) {
  const entry = { what, stop };
  unfinished.add(entry);
  return () => {
    if (unfinished.has(entry)) stopNow(entry);
  };
}

/** @returns {number} how many stops have not finished: each one that was tried already said why */
export function unfinishedStops() {
  return unfinished.size;
}

function stopNow(entry) {
  try {
    entry.stop();
    unfinished.delete(entry);
  } catch (error) {
    reportUnfinished(entry, error);
  }
}

function reportUnfinished({ what }, error) {
  const why = error instanceof Error ? error.message : String(error);
  printError(`could not stop ${what}: ${why}`);
}
