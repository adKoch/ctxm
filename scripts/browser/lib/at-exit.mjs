// What the check started is stopped when it ends, however it ends: by itself, by an error, or by a signal that
// check.mjs turns into an exit. Each port hands its stop here; nothing is ever stopped by name.
// Every stop is tried even when another one throws. A stop that throws stays registered and is tried again: by
// finishStops at the end of a run, and once more at exit. Only a stop that also fails its retry is reported, once,
// in one line; a stop that a retry ended is never mentioned.

import { printError } from "./terminal.mjs";

/** @type {Set<{ what: string, stop: () => void, failure?: unknown, reported?: boolean }>} stops not yet finished */
const unfinished = new Set();
process.once("exit", () => {
  for (const entry of unfinished) stopNow(entry);
  reportUnfinished();
});

/**
 * @param {string} what the thing the stop ends, for the line that says it could not
 * @param {() => void} stop synchronous, and safe to call when the thing has already ended; throws when it could not
 *   finish
 * @returns {() => void} stops now; it never throws, a stop that cannot finish is kept for finishStops and the exit
 */
export function stoppedAtExit(what, stop) {
  const entry = { what, stop };
  unfinished.add(entry);
  return () => {
    if (unfinished.has(entry)) stopNow(entry);
  };
}

/**
 * Tries every unfinished stop again and says, one line each, which still could not finish.
 * @returns {number} how many could not
 */
export function finishStops() {
  for (const entry of unfinished) stopNow(entry);
  reportUnfinished();
  return unfinished.size;
}

/** @param {{ what: string, stop: () => void, failure?: unknown, reported?: boolean }} entry */
function stopNow(entry) {
  try {
    entry.stop();
    unfinished.delete(entry);
  } catch (error) {
    entry.failure = error;
  }
}

function reportUnfinished() {
  for (const entry of unfinished) {
    if (entry.reported || entry.failure === undefined) continue;
    entry.reported = true;
    const why = entry.failure instanceof Error ? entry.failure.message : String(entry.failure);
    printError(`could not stop ${entry.what}: ${why}`);
  }
}
