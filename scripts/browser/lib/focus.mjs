// Where the keyboard's focus is, whether it shows, and moving it with Tab (.claude/rules/web-ui.md rule 11: every
// control reachable from the keyboard, with a visible focus). What runs in the page is in in-page/focus.mjs.

import { press } from "./input.mjs";
import { inPageScript } from "./page.mjs";

const FOCUS = inPageScript("focus.mjs");

/**
 * @typedef {object} FocusedControl
 * @property {string} control `<TAG> "<its name>"`
 * @property {number} position its place among the page's elements, to tell two of the same name apart
 * @property {boolean} shown whether its focus shows
 */

/**
 * Keeps how every element looks without focus, so a focus that changes nothing is told from one that shows. Call it
 * on the screen, before the keys that move the focus there.
 * @param {import("./page.mjs").Page} page
 */
export function rememberUnfocusedLooks(page) {
  return page.callInPage(FOCUS, "rememberUnfocusedLooks");
}

/**
 * @param {import("./page.mjs").Page} page
 * @returns {Promise<FocusedControl | null>} null when the document itself has the focus
 */
export function focusedControl(page) {
  return page.callInPage(FOCUS, "focusedControl");
}

/**
 * Presses Tab until the focus comes back to the first control it reached, or `most` times. The document, where Tab
 * passes on its way round, is no stop. A control that keeps the focus (a trap) ends the walk as well, unclosed.
 * @param {import("./page.mjs").Page} page @param {number} most
 * @returns {Promise<{ stops: FocusedControl[], closed: boolean }>} each control reached, once, in order, and whether
 *   the focus came round to the first, so the stops are all there are
 */
export async function tabStops(page, most) {
  const stops = [];
  for (let pressed = 0; pressed < most; pressed += 1) {
    await press(page, "Tab");
    const focused = await focusedControl(page);
    if (focused === null) continue;
    if (focused.position === stops[0]?.position) return { stops, closed: true };
    if (focused.position === stops.at(-1)?.position) break;
    stops.push(focused);
  }
  return { stops, closed: false };
}

/**
 * Presses Tab until a control whose name holds the words has the focus, at most `most` times.
 * @param {import("./page.mjs").Page} page @param {string} words @param {number} most
 * @returns {Promise<boolean>} whether one has it
 */
export async function tabTo(page, words, most) {
  for (let pressed = 0; pressed < most; pressed += 1) {
    await press(page, "Tab");
    if ((await focusedControl(page))?.control.includes(words)) return true;
  }
  return false;
}
