// How the page looks: the window's size, the colour scheme, the contrast of every text against what is behind it,
// and whether the page scrolls sideways (.claude/rules/web-ui.md rules 10 and 12: 4.5:1 for text in both themes,
// phone width without sideways scrolling). What runs in the page is in in-page/contrast.mjs and in-page/width.mjs.

import { inPageScript } from "./page.mjs";

const CONTRAST = inPageScript("contrast.mjs");
const WIDTH = inPageScript("width.mjs");

/**
 * Sets the page's width and height in CSS pixels, as a desktop window.
 * @param {import("./page.mjs").Page} page
 * @param {number} width
 */
export function setSize(page, width, height = 900) {
  return page.command("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
}

/**
 * Sets the page's width and height in CSS pixels, as a phone: the page's viewport tag decides its layout width.
 * @param {import("./page.mjs").Page} page
 * @param {number} width
 */
export function setPhoneSize(page, width, height = 780) {
  return page.command("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 2, mobile: true });
}

/** @param {import("./page.mjs").Page} page @param {"light" | "dark"} scheme what `prefers-color-scheme` answers */
export function setColorScheme(page, scheme) {
  return page.command("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
}

/**
 * The visible texts below their contrast limit: 4.5:1, or 3:1 for large text (24 px, or 18.66 px bold).
 * @param {import("./page.mjs").Page} page
 * @returns {Promise<string[]>} `<ratio> <TAG>.<classes> "<the text's start>"` per element, empty when all pass
 */
export function lowContrastTexts(page) {
  return page.callInPage(CONTRAST, "textsBelowTheirLimit");
}

/**
 * Which of the boxes scroll sideways: the page itself (`:root`), and any box that scrolls by itself so the page does
 * not.
 * @param {import("./page.mjs").Page} page @param {string[]} selectors the boxes
 * @returns {Promise<{ window: number, scrolling: string[], sticking: string[] }>} the window's width, each box that
 *   scrolls with its widths, and what sticks out of them; nothing scrolls when `scrolling` is empty
 */
export function sidewaysScrolling(page, selectors) {
  return page.callInPage(WIDTH, "sidewaysScroll", [selectors]);
}
