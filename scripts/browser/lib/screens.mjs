// Steps that know ctxm's screens, shared by the drivers: opening the app or a screen by its address, leaving a screen
// with unsaved changes, finding a project, working in the merge view. A step a second driver needs moves here from
// the first.

import { insertText, selectAll, typeLines } from "./input.mjs";
import { sleep } from "./page.mjs";

/** The text of the screen shown, without the sidebar, as an expression of the page. */
export const SCREEN_TEXT = "(document.querySelector('main')?.innerText??'')";
/**
 * The boxes that would scroll sideways if a screen were too wide: the page, and `main`, which scrolls by itself so
 * the page does not (web/src/lib/shell/Frame.svelte). A box inside a screen that scrolls on purpose (a graph, an
 * editor) is not among them.
 */
export const SCREEN_BOXES = [":root", "main"];
const SETTLE_POLL_MS = 200;
const SETTLE_MS = 5_000;
const MERGE_RESULT = ".cm-merge-a .cm-content";
const LEAVE_UNSAVED = `(()=>{const d=document.querySelector('dialog[open]');const b=d&&[...d.querySelectorAll('button')].find(x=>x.textContent.trim()==='Leave without saving');if(b)b.click()})()`;
/** The lines of the merge view's result as the editor shows them, as an expression of the page. */
export const MERGE_RESULT_LINES = "[...document.querySelectorAll('.cm-merge-a .cm-line')].map(l=>l.textContent)";
const PROJECT_LINKS = `[...document.querySelectorAll('main section.card button, main section.card a')].map(b=>b.textContent.trim())`;

/**
 * Loads the app at the address `ctxm serve` printed and waits for its navigation.
 * @param {import("./page.mjs").Page} page
 * @param {string} address
 */
export async function openApp(page, address) {
  await page.load(address);
  await page.waitFor("!!document.querySelector('nav')", "the app to load");
}

/**
 * @typedef {object} Screen one screen of the app, as a driver visits it
 * @property {string} name for the verdicts and the log
 * @property {string} address its `#/…` address
 * @property {string} heading how its title starts
 */

/**
 * Moves the loaded app to the screen's address and waits until the screen shows its title and its text stops
 * changing.
 * @param {import("./page.mjs").Page} page @param {Screen} screen
 */
export async function openScreen(page, screen) {
  await page.goToHash(screen.address);
  await page.waitFor(titleStarts(screen.heading), `the screen ${screen.name}`);
  await screenSettles(page);
}

/** @param {string} heading @returns {string} an expression of the page: the screen's title starts with the words */
export function titleStarts(heading) {
  return `(document.querySelector('main h2')?.textContent??'').trim().startsWith(${JSON.stringify(heading)})`;
}

/**
 * An address the tab came to, as a verdict may name it: one holding the token is only said to (the token stays out of
 * logs, wiki/pages/web-ui/checks/browser-drivers/boundary.md).
 * @param {string} address
 */
export function addressInVerdict(address) {
  return address.includes("token") ? "an address holding the token" : address;
}

/**
 * Waits until the app shows a screen, whichever, and the screen's text stops changing: after a reload or a step in
 * history, where the driver expects one screen and a break would show another.
 * @param {import("./page.mjs").Page} page @returns {Promise<{ address: string, text: string }>} where the tab is, and
 *   what the screen shows
 */
export async function shownScreen(page) {
  await page.waitFor("!!document.querySelector('main h2')", "a screen with a title");
  await screenSettles(page);
  return page.evaluate(`({address:location.hash,text:${SCREEN_TEXT}})`);
}

/**
 * Waits until the screen's text is the same twice, a moment apart: what the screen loads has come.
 * @param {import("./page.mjs").Page} page
 */
export async function screenSettles(page) {
  let before = await page.evaluate(SCREEN_TEXT);
  for (let waited = 0; waited < SETTLE_MS; waited += SETTLE_POLL_MS) {
    await sleep(SETTLE_POLL_MS);
    const now = await page.evaluate(SCREEN_TEXT);
    if (now === before) return;
    before = now;
  }
  throw new Error(`the screen's text still changed after ${SETTLE_MS / 1000} s`);
}

/**
 * Clicks, then answers the app's question about unsaved changes with "Leave without saving" when it asks.
 * @param {import("./page.mjs").Page} page
 * @param {string} label
 */
export async function clickLeaving(page, label) {
  await page.click(label);
  await leaveUnsaved(page);
}

/**
 * Goes back in history, as the app has no Back button, leaving unsaved changes when asked.
 * @param {import("./page.mjs").Page} page
 */
export async function backLeaving(page) {
  await page.back();
  await leaveUnsaved(page);
}

/** @param {import("./page.mjs").Page} page */
async function leaveUnsaved(page) {
  await page.evaluate(LEAVE_UNSAVED);
  await sleep(200);
}

/**
 * @param {import("./page.mjs").Page} page
 * @returns {Promise<string[]>} the projects screen's links, each a project's path as shown
 */
export function projectLinks(page) {
  return page.evaluate(PROJECT_LINKS);
}

/**
 * Opens the merge view by the button with this label (`resolve <file>`) and waits for its editors.
 * @param {import("./page.mjs").Page} page
 * @param {string} label
 */
export async function openConflict(page, label) {
  await clickLeaving(page, label);
  await page.waitFor(`!!document.querySelector('${MERGE_RESULT}')`, "the merge view");
  await sleep(500);
}

/**
 * Replaces the merge view's result by typing the lines.
 * @param {import("./page.mjs").Page} page
 * @param {string[]} lines
 */
export async function typeMergeResult(page, lines) {
  await selectMergeResult(page);
  await typeLines(page, lines);
}

/**
 * Replaces the merge view's result by one insertion of the whole text.
 * @param {import("./page.mjs").Page} page
 * @param {string} text
 */
export async function insertMergeResult(page, text) {
  await selectMergeResult(page);
  await insertText(page, text);
}

/**
 * Focuses the merge view's result and selects all of it.
 * @param {import("./page.mjs").Page} page
 */
export async function selectMergeResult(page) {
  await page.evaluate(`document.querySelector('${MERGE_RESULT}').focus()`);
  await selectAll(page);
}

/**
 * @param {import("./page.mjs").Page} page
 * @returns {Promise<string[]>} the lines of the merge view's result as the editor shows them
 */
export function mergeResultLines(page) {
  return page.evaluate(MERGE_RESULT_LINES);
}
