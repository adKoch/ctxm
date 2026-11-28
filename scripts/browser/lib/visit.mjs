// One driver's visit: a browser of its own, on a tab that shows one address. Two ways in: an address somebody
// already serves (a probe on the Vite dev server with the stub), or a fixture root that `ctxm serve` serves here.

import { join } from "node:path";
import { startBrowser } from "./chromium.mjs";
import { openTab } from "./devtools.mjs";
import { Page } from "./page.mjs";
import { startServer } from "./server.mjs";

/**
 * @typedef {object} Browsing a browser with one tab
 * @property {Page} page
 * @property {string} product what the browser calls itself
 * @property {() => void} refuseLateListeners throws a Refusal when the browser listens where its start would have
 *   refused it to: call it when the driving is over, before `close`
 * @property {() => void} close stops what was started, by PID
 */

/**
 * Starts a browser and opens a tab.
 * @param {import("./chromium.mjs").BrowserPlace} place the browser, the setpriv that starts it, and the driver's
 *   own folder
 * @returns {Promise<Browsing>}
 */
export async function browse(place) {
  const browser = await startBrowser(place);
  try {
    const page = new Page(await openTab(browser.devTools));
    return { page, product: browser.product, refuseLateListeners: browser.refuseLateListeners, close: browser.stop };
  } catch (error) {
    browser.stop();
    throw error;
  }
}

/**
 * Serves the fixture root with `ctxm serve`, then starts a browser for it.
 * @param {import("./chromium.mjs").BrowserPlace} place its setpriv starts the server too
 * @param {string} ctxm the binary to serve with, by its whole path
 * @param {NodeJS.ProcessEnv} environment the fixture root's
 * @returns {Promise<Browsing & { address: string }>} `address` holds the server's token: load it, never log it
 *   (server.mjs's withoutToken); `close` stops the server too
 */
export async function browseServedRoot(place, ctxm, environment) {
  const server = await startServer({ ctxm, setpriv: place.setpriv }, environment);
  try {
    const browsing = await browse(place);
    return { ...browsing, address: server.address, close: () => closeBoth(browsing, server) };
  } catch (error) {
    server.stop();
    throw error;
  }
}

/** A stop never throws: one that fails is kept and reported by at-exit.mjs. The `finally` keeps the server's stop
 * should that ever change. */
/** @param {Browsing} browsing @param {{ stop: () => void }} server */
function closeBoth(browsing, server) {
  try {
    browsing.close();
  } finally {
    server.stop();
  }
}

/** What a driver gets: the page, the address to load, its fixture root, and where its evidence goes. */
export class Visit {
  /**
   * @param {object} parts
   * @param {Page} parts.page
   * @param {string} parts.address what `ctxm serve` printed, with its token
   * @param {import("../fixtures/root.mjs").Root} parts.root
   * @param {import("./report.mjs").Report} parts.report
   * @param {string} parts.shots the folder for screenshots
   */
  constructor({ page, address, root, report, shots }) {
    this.page = page;
    this.address = address;
    this.root = root;
    this.report = report;
    this.shots = shots;
  }

  /**
   * Writes the page's text to the log under a title, for the reader.
   * @param {string} title
   */
  async show(title) {
    this.report.log(`\n=== ${title} ===`);
    this.report.log(await this.page.text());
  }

  /**
   * Saves a screenshot as `<name>.png` in the driver's shots folder.
   * @param {string} name
   */
  shot(name) {
    return this.page.saveScreenshot(join(this.shots, `${name}.png`));
  }
}
