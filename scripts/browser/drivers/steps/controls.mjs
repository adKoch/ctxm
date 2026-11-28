// The controls of the look and keyboard checks: each plants on the screen what its check must find, so a check that
// went blind fails the run instead of passing it (as the CSP control does, csp.mjs). What is planted gets its look from
// the DOM's style properties, which the page's CSP allows, and is removed again.

import { focusedControl, rememberUnfocusedLooks } from "../../lib/focus.mjs";
import { lowContrastTexts, sidewaysScrolling } from "../../lib/look.mjs";
import { SCREEN_BOXES } from "../../lib/screens.mjs";

const PLANTED = "ctxm-planted-control";
const REMOVE_PLANTED = `document.getElementById('${PLANTED}')?.remove()`;
const FAINT_TEXT = "a planted faint text";
const INVISIBLE_TEXT = "a planted invisible text";
const PLAIN_BUTTON = "a planted button";

/** @param {import("../../lib/visit.mjs").Visit} visit */
export async function expectTheContrastControl({ page, report }) {
  await plant(page, { tag: "p", text: FAINT_TEXT, look: { color: "#777", background: "#888" } });
  const found = (await lowContrastTexts(page)).some((text) => text.includes(FAINT_TEXT));
  await page.evaluate(REMOVE_PLANTED);
  report.expect(found, "the contrast check finds a planted faint text");
}

/**
 * A text the colour of the page's canvas is invisible in either scheme: the check must read what is behind it, where
 * nothing paints too, as the scheme paints it.
 * @param {import("../../lib/visit.mjs").Visit} visit @param {"light" | "dark"} scheme
 */
export async function expectTheCanvasContrastControl({ page, report }, scheme) {
  const canvas = scheme === "dark" ? "#000" : "#fff";
  await plant(page, { tag: "p", text: INVISIBLE_TEXT, look: { color: canvas, background: "transparent" } });
  const found = (await lowContrastTexts(page)).some((text) => text.includes(INVISIBLE_TEXT));
  await page.evaluate(REMOVE_PLANTED);
  report.expect(found, `the contrast check finds a planted text the colour of the canvas (${scheme})`);
}

/** @param {import("../../lib/visit.mjs").Visit} visit */
export async function expectTheWidthControl({ page, report }) {
  await plant(page, { tag: "div", text: "a planted wide box", look: { width: "4000px" } });
  const { scrolling } = await sidewaysScrolling(page, SCREEN_BOXES);
  await page.evaluate(REMOVE_PLANTED);
  report.expect(scrolling.length > 0, "the width check sees a planted wide box scroll the screen sideways");
}

/** @param {import("../../lib/visit.mjs").Visit} visit */
export async function expectTheFocusControl({ page, report }) {
  await plant(page, { tag: "button", text: PLAIN_BUTTON, look: { outline: "none", boxShadow: "none" } });
  await rememberUnfocusedLooks(page);
  await page.evaluate(`document.getElementById('${PLANTED}').focus()`);
  const focused = await focusedControl(page);
  await page.evaluate(REMOVE_PLANTED);
  const seen = focused?.control.includes(PLAIN_BUTTON) === true && !focused.shown;
  report.expect(seen, "the focus check sees a planted button whose focus does not show");
}

/**
 * Puts the element first on the screen.
 * @param {import("../../lib/page.mjs").Page} page
 * @param {{ tag: string, text: string, look: Record<string, string> }} element `look` holds style properties
 */
function plant(page, { tag, text, look }) {
  return page.evaluate(
    `(()=>{const e=document.createElement(${JSON.stringify(tag)});e.id='${PLANTED}';e.textContent=${JSON.stringify(text)};Object.assign(e.style,${JSON.stringify(look)});document.querySelector('main').prepend(e)})()`,
  );
}
