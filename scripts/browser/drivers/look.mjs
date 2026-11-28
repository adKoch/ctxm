// Every screen of the tour in both colour schemes, as a desktop window and at phone width: each text meets its
// contrast limit, and at phone width no screen scrolls sideways (.claude/rules/web-ui.md rules 10 and 12). The
// controls come first in each scheme, and the two schemes must paint the page differently, or a clean run would
// prove nothing. Screenshots of every screen go to the shots folder, for the reader.

import { lowContrastTexts, setColorScheme, setPhoneSize, setSize, sidewaysScrolling } from "../lib/look.mjs";
import { openApp, openScreen, SCREEN_BOXES } from "../lib/screens.mjs";
import { expectTheCanvasContrastControl, expectTheContrastControl, expectTheWidthControl } from "./steps/controls.mjs";
import { expectNoCspViolation } from "./steps/csp.mjs";
import { expectShownEscaped } from "./steps/hostile.mjs";
import { HOSTILE_SCREEN, TOUR_FIXTURES, tourOf } from "./steps/tour.mjs";

export const look = { name: "look", inDefaultRun: true, fixtures: TOUR_FIXTURES, drive };

/** @type {("light" | "dark")[]} */
const SCHEMES = ["light", "dark"];
const DESKTOP_WIDTH = 1280;
/** .claude/rules/web-ui.md rule 12: "about 360 px". */
const PHONE_WIDTH = 360;
const PAGE_COLOURS =
  "getComputedStyle(document.documentElement).backgroundColor+' '+getComputedStyle(document.body).color";

/** @param {import("../lib/visit.mjs").Visit} visit */
async function drive(visit) {
  await openApp(visit.page, visit.address);
  const tour = tourOf(visit.root);
  const colours = [];
  for (const scheme of SCHEMES) {
    await setColorScheme(visit.page, scheme);
    colours.push(await visit.page.evaluate(PAGE_COLOURS));
    await expectReadableAsDesktop(visit, tour, scheme);
    await expectReadableAtPhoneWidth(visit, tour, scheme);
  }
  visit.report.expect(colours[0] !== colours[1], `the two schemes paint the page differently: ${colours.join(" / ")}`);
  await expectNoCspViolation(visit);
}

/**
 * @param {import("../lib/visit.mjs").Visit} visit
 * @param {import("../lib/screens.mjs").Screen[]} tour
 * @param {"light" | "dark"} scheme
 */
async function expectReadableAsDesktop(visit, tour, scheme) {
  await setSize(visit.page, DESKTOP_WIDTH);
  await expectTheContrastControl(visit);
  await expectTheCanvasContrastControl(visit, scheme);
  for (const screen of tour) {
    await openScreen(visit.page, screen);
    await expectContrast(visit, screen, `${scheme}, ${DESKTOP_WIDTH} px`);
    if (screen.name === HOSTILE_SCREEN) await expectShownEscaped(visit, `the ${screen.name}, ${scheme}`);
  }
}

/**
 * @param {import("../lib/visit.mjs").Visit} visit
 * @param {import("../lib/screens.mjs").Screen[]} tour
 * @param {"light" | "dark"} scheme
 */
async function expectReadableAtPhoneWidth(visit, tour, scheme) {
  await setPhoneSize(visit.page, PHONE_WIDTH);
  const width = await visit.page.evaluate("innerWidth");
  visit.report.expect(width === PHONE_WIDTH, `the phone's window is ${PHONE_WIDTH} px wide (${width})`);
  await expectTheWidthControl(visit);
  for (const screen of tour) {
    await openScreen(visit.page, screen);
    await expectContrast(visit, screen, `${scheme}, ${PHONE_WIDTH} px`);
    await expectNoSidewaysScroll(visit, screen, scheme);
  }
}

/**
 * @param {import("../lib/visit.mjs").Visit} visit
 * @param {import("../lib/screens.mjs").Screen} screen
 * @param {string} where
 */
async function expectContrast(visit, screen, where) {
  const low = await lowContrastTexts(visit.page);
  await visit.shot(`${where.replace(/\W+/g, "-")}-${screen.name.replace(/\W+/g, "-")}`);
  const named = low.length > 0 ? `; below: ${low.join("; ")}` : "";
  visit.report.expect(low.length === 0, `every text of the ${screen.name} meets its contrast limit (${where})${named}`);
}

/**
 * @param {import("../lib/visit.mjs").Visit} visit
 * @param {import("../lib/screens.mjs").Screen} screen
 * @param {"light" | "dark"} scheme
 */
async function expectNoSidewaysScroll(visit, screen, scheme) {
  const { scrolling, sticking } = await sidewaysScrolling(visit.page, SCREEN_BOXES);
  const named =
    scrolling.length > 0 ? `; scrolling: ${scrolling.join(", ")}; sticking out: ${sticking.join("; ")}` : "";
  visit.report.expect(
    scrolling.length === 0,
    `the ${screen.name} does not scroll sideways at ${PHONE_WIDTH} px (${scheme})${named}`,
  );
}
