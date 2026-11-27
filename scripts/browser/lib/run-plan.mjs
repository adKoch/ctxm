// What a run of the check is, decided without starting anything: which drivers, what the summary says, how it ends.

import { Refusal } from "./guards.mjs";

/** @typedef {import("../drivers/index.mjs").Driver} Driver */

/**
 * @param {string[]} names the script's arguments @param {Driver[]} drivers
 * @returns {Driver[]} the named drivers, or the default run's when none is named
 */
export function chosenDrivers(names, drivers) {
  if (names.length === 0) {
    return drivers.filter((driver) => driver.inDefaultRun);
  }
  const known = new Map(drivers.map((driver) => [driver.name, driver]));
  if (!names.every((name) => known.has(name))) {
    throw new Refusal(`unknown driver; the drivers are: ${[...known.keys()].join(", ")}`);
  }
  return [...new Set(names)].map((name) => /** @type {Driver} */ (known.get(name)));
}

/**
 * @param {{ name: string, failures: number, seconds: number, log: string }} result `log` as shown to the reader
 * @returns {string} one line of the summary: name (padded to 20), result, time and log
 */
export function summaryLine({ name, failures, seconds, log }) {
  const verdict = failures === 0 ? "ok" : "FAILED";
  return `${name.padEnd(20)} ${verdict.padEnd(8)} ${seconds}s (${log})`;
}

/** @param {{ failures: number }[]} results @returns {number} how many drivers failed */
export function failedDrivers(results) {
  return results.filter((result) => result.failures > 0).length;
}
