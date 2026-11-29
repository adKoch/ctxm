// Runs one driver: a folder of its own in the run's folder, a fresh fixture root, a server and a browser of its
// own, then the driver, then the stop. Drivers share nothing, so they run at the same time.

import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { makeRoot } from "../fixtures/root.mjs";
import { Refusal } from "./guards.mjs";
import { Report } from "./report.mjs";
import { withoutToken } from "./server.mjs";
import { browseServedRoot, Visit } from "./visit.mjs";

/**
 * @typedef {object} DriverRun
 * @property {string} binary the browser
 * @property {string} setpriv the setpriv that starts each child
 * @property {string} ctxm the `ctxm` under test
 * @property {string} cacheFolder
 * @property {string} folder this run's folder in the cache folder
 */

/**
 * @param {import("../drivers/index.mjs").Driver} driver
 * @param {DriverRun} run
 * @param {typeof browseServedRoot} [browse] starts the server and the browser; the tests give one of doubles
 * @returns {Promise<{ name: string, failures: number, seconds: number, log: string, product: string | undefined }>}
 */
export async function runDriver(driver, run, browse = browseServedRoot) {
  const started = Date.now();
  const place = makeDriverFolders(run.folder, driver.name);
  const report = new Report(place.log);
  const product = await driveReporting(driver, run, { place, report, browse });
  const seconds = Math.round((Date.now() - started) / 1000);
  return { name: driver.name, failures: report.failures, seconds, log: place.log, product };
}

/** @param {string} runFolder @param {string} name */
function makeDriverFolders(runFolder, name) {
  const folder = join(runFolder, name);
  const place = {
    folder,
    root: join(folder, "root"),
    shots: join(folder, "shots"),
    log: join(runFolder, `${name}.log`),
  };
  mkdirSync(place.root, { recursive: true });
  mkdirSync(place.shots);
  return place;
}

/**
 * An error ends the driver as failed, with a screenshot when there is a page; a refusal of a guard ends the check, at
 * the start or when the browser's listeners are read again at the end.
 * @param {import("../drivers/index.mjs").Driver} driver
 * @param {DriverRun} run
 * @param {{ place: ReturnType<typeof makeDriverFolders>, report: import("./report.mjs").Report,
 *   browse: typeof browseServedRoot }} parts
 */
async function driveReporting(driver, run, { place, report, browse }) {
  let browsing;
  try {
    const root = fixtureRoot(driver, place.root, run.ctxm);
    browsing = await browse(browserPlaceIn(run, place.folder), run.ctxm, root.environment());
    report.log("BROWSER", browsing.product, run.binary);
    report.log("SERVER", withoutToken(browsing.address));
    await driver.drive(new Visit({ ...browsing, root, report, shots: place.shots }));
  } catch (error) {
    if (error instanceof Refusal) throw namedForDriver(error, driver);
    report.fail(error);
    await browsing?.page.saveScreenshot(join(place.shots, "failed.png")).catch(() => {});
  } finally {
    if (browsing) endBrowsing(browsing, driver);
  }
  return browsing?.product;
}

/**
 * A listener the browser opened during the run is refused as one at its start; the refusal comes after the stop.
 * @param {import("./visit.mjs").Browsing} browsing
 * @param {import("../drivers/index.mjs").Driver} driver
 */
function endBrowsing(browsing, driver) {
  try {
    browsing.refuseLateListeners();
  } catch (error) {
    throw namedForDriver(error, driver);
  } finally {
    browsing.close();
  }
}

/**
 * Tells which driver's browser a refusal is about: drivers run at once, and each has a log of its own.
 * @param {unknown} error
 * @param {import("../drivers/index.mjs").Driver} driver
 */
function namedForDriver(error, driver) {
  return error instanceof Refusal ? new Refusal(`the driver ${driver.name}: ${error.message}`) : error;
}

/** @param {import("../drivers/index.mjs").Driver} driver @param {string} folder @param {string} ctxm */
function fixtureRoot(driver, folder, ctxm) {
  const root = makeRoot(folder, ctxm);
  for (const fixture of driver.fixtures) {
    fixture(root);
  }
  return root;
}

/**
 * @param {DriverRun} run
 * @param {string} folder
 * @returns {import("./chromium.mjs").BrowserPlace} the run's two programs and cache folder, the driver's own folder
 */
function browserPlaceIn(run, folder) {
  return { binary: run.binary, setpriv: run.setpriv, cacheFolder: run.cacheFolder, folder };
}
