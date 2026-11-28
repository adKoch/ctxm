// The real-browser check (scripts/browser-check.sh): drives the web UI of `ctxm serve` in the flake's Chromium.
// Usage: node check.mjs [driver ...]   Without a name it runs the default drivers (drivers/index.mjs), all at once,
// after the kill check (lib/kill-check.mjs), which runs first and alone in every run.
// Reads CTXM_CHROMIUM and CTXM_SETPRIV (the `browser` shell's) and CTXM_BINARY (the ctxm to check; default
// target/debug/ctxm).
// Everything it writes is in .cache/browser-check/<run>/: a log per driver, its screenshots and its fixture root.
// Exit: 0 when the kill check and every driver passed and everything they started was stopped; 1 when one of them
// failed, a stop could not finish (each says so, then one closing line), or the check refused: at the start, or when
// a browser listened where it must not at the end of its driver.

import { accessSync, constants, mkdirSync, mkdtempSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { DRIVERS } from "./drivers/index.mjs";
import { finishStops } from "./lib/at-exit.mjs";
import { flakeSetpriv } from "./lib/children.mjs";
import { flakeBrowser } from "./lib/chromium.mjs";
import { runDriver } from "./lib/driver-run.mjs";
import { Refusal } from "./lib/guards.mjs";
import { checkBrowserEndsWithKill } from "./lib/kill-check.mjs";
import { chosenDrivers, failedDrivers, summaryLine } from "./lib/run-plan.mjs";
import { escaped, printError } from "./lib/terminal.mjs";

const REPO_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const CACHE_FOLDER = join(REPO_ROOT, ".cache");
const ENDING_SIGNALS = { SIGHUP: 1, SIGINT: 2, SIGTERM: 15 };

endAsExitOnSignals();
main().then(
  (failed) => process.exit(failed === 0 ? 0 : 1),
  (error) => {
    printError(error.message);
    process.exit(1);
  },
);

async function main() {
  const drivers = chosenDrivers(process.argv.slice(2), DRIVERS);
  for (const driver of drivers) driver.refuseSettings?.(process.env);
  const run = {
    binary: flakeBrowser(process.env),
    setpriv: flakeSetpriv(process.env),
    ctxm: ctxmUnderTest(process.env),
    ...makeRunFolder(),
  };
  const killCheck = await checkBrowserEndsWithKill(run);
  const results = [killCheck, ...(await Promise.all(drivers.map((driver) => runDriver(driver, run))))];
  printSummary(results, run.binary);
  const failed = failedDrivers(results);
  if (failed > 0) printError(`${failed} driver(s) failed`);
  const unstopped = finishStops();
  if (unstopped > 0) printError(`${unstopped} thing(s) the check started could not be stopped (above), so it exits 1`);
  return failed + unstopped;
}

/** A signal ends the check as an exit, so everything it started is stopped on the way out (lib/at-exit.mjs). */
function endAsExitOnSignals() {
  for (const [signal, number] of Object.entries(ENDING_SIGNALS)) {
    process.on(signal, () => process.exit(128 + number));
  }
}

/** @param {NodeJS.ProcessEnv} environment */
function ctxmUnderTest(environment) {
  const path = resolve(REPO_ROOT, environment.CTXM_BINARY || "target/debug/ctxm");
  try {
    accessSync(path, constants.X_OK);
  } catch {
    throw new Refusal(`no ctxm to check at ${shown(path)}; run scripts/build.sh, or set CTXM_BINARY to one`);
  }
  return path;
}

function makeRunFolder() {
  mkdirSync(join(CACHE_FOLDER, "browser-check"), { recursive: true });
  return { cacheFolder: CACHE_FOLDER, folder: mkdtempSync(join(CACHE_FOLDER, "browser-check", "run-")) };
}

/**
 * @param {{ product: string | undefined, log: string, name: string, failures: number, seconds: number }[]} results
 * @param {string} binary
 */
function printSummary(results, binary) {
  const product = results.find((result) => result.product)?.product ?? "not started";
  console.log(`${"browser".padEnd(20)} ${escaped(product)} (${escaped(binary)})`);
  for (const result of results) {
    console.log(summaryLine({ ...result, log: escaped(shown(result.log)) }));
  }
}

/**
 * A path as the reader sees it: from the repository's root when it is inside.
 * @param {string} path
 */
function shown(path) {
  const inside = relative(REPO_ROOT, path);
  return inside.startsWith("..") ? path : inside;
}
