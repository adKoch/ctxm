// Every screen of the tour keeps its address and what it shows through a reload, then through back and forward over
// the whole tour; the server's token is never part of an address, a history entry or the page's text
// (.claude/rules/web-ui.md rules 3 and 7; wiki/pages/web-ui/screens/addresses/README.md). The hostile project's name
// shows escaped before and after its reload.

import { addressInVerdict, openApp, openScreen, shownScreen } from "../lib/screens.mjs";
import { expectShownEscaped } from "./steps/hostile.mjs";
import { expectWholeTourRead, HOSTILE_SCREEN, TOUR_FIXTURES, tourOf } from "./steps/tour.mjs";

export const addresses = { name: "addresses", inDefaultRun: true, fixtures: TOUR_FIXTURES, drive };

/** @param {import("../lib/visit.mjs").Visit} visit */
async function drive(visit) {
  await openApp(visit.page, visit.address);
  const tour = tourOf(visit.root);
  const shown = [];
  for (const screen of tour) {
    shown.push(await expectKeptByReload(visit, screen));
  }
  expectWholeTourRead(visit.report, shown.length, tour);
  await expectOneEntryPerScreen(visit, tour);
  const holdingToken = await expectKeptByBackAndForward(visit, tour, shown);
  expectNoToken(visit, holdingToken);
}

/**
 * Opens the screen by its address, reloads it, and expects the same address showing the same text.
 * @param {import("../lib/visit.mjs").Visit} visit @param {import("../lib/screens.mjs").Screen} screen
 * @returns {Promise<string>} what the screen showed
 */
async function expectKeptByReload(visit, screen) {
  await openScreen(visit.page, screen);
  const before = await shownScreen(visit.page);
  await expectHostileEscaped(visit, screen, "before a reload");
  await visit.page.reload();
  const after = await shownScreen(visit.page);
  expectSame(visit, { before, after }, `a reload keeps the ${screen.name} at its address, showing the same`);
  await expectHostileEscaped(visit, screen, "after a reload");
  return before.text;
}

/**
 * @param {import("../lib/visit.mjs").Visit} visit
 * @param {import("../lib/screens.mjs").Screen} screen
 * @param {string} when
 */
async function expectHostileEscaped(visit, screen, when) {
  if (screen.name === HOSTILE_SCREEN) await expectShownEscaped(visit, `the ${screen.name} ${when}`);
}

/**
 * The walk back reaches the entry openApp loaded only while the tour's first screen is where the app lands, so that
 * opening it added no entry: the history is then the blank page the browser starts on and one entry per screen. A
 * screen put before the first, or an app that lands elsewhere, would leave that entry unread; this fails instead.
 * @param {import("../lib/visit.mjs").Visit} visit
 * @param {import("../lib/screens.mjs").Screen[]} tour
 */
async function expectOneEntryPerScreen({ page, report }, tour) {
  const entries = await page.evaluate("history.length");
  report.expect(
    entries === tour.length + 1,
    `the history holds ${tour.length + 1} entries, the blank page and one per screen of the tour; it holds ${entries}`,
  );
}

/**
 * The tour left one history entry per screen, in its order: back walks them to the first, forward to the last. Each
 * entry is read for the token as it is shown.
 * @param {import("../lib/visit.mjs").Visit} visit
 * @param {import("../lib/screens.mjs").Screen[]} tour
 * @param {string[]} shown
 * @returns {Promise<string[]>} where the token was found
 */
async function expectKeptByBackAndForward(visit, tour, shown) {
  /** @type {string[]} */
  const holdingToken = [];
  for (let index = tour.length - 2; index >= 0; index -= 1) {
    await visit.page.back();
    await expectShownAt(visit, "back", { screen: tour[index], text: shown[index] });
    await noteIfHoldingToken(visit, holdingToken, `back at the ${tour[index].name}`);
  }
  for (let index = 1; index < tour.length; index += 1) {
    await visit.page.forward();
    await expectShownAt(visit, "forward", { screen: tour[index], text: shown[index] });
    await noteIfHoldingToken(visit, holdingToken, `forward at the ${tour[index].name}`);
  }
  return holdingToken;
}

/**
 * @param {import("../lib/visit.mjs").Visit} visit
 * @param {string} way
 * @param {{ screen: import("../lib/screens.mjs").Screen, text: string }} expected
 */
async function expectShownAt(visit, way, { screen, text }) {
  const before = { address: screen.address, text };
  const after = await shownScreen(visit.page);
  expectSame(visit, { before, after }, `${way} comes to the ${screen.name} at its address, showing what it showed`);
}

/**
 * The verdict names the address the tab came to when it is not the one expected, unless it holds the token.
 * @param {import("../lib/visit.mjs").Visit} visit
 * @param {{ before: { address: string, text: string }, after: { address: string, text: string } }} changes
 * @param {string} what
 */
function expectSame({ report }, { before, after }, what) {
  const elsewhere = after.address === before.address ? "" : `; came to ${addressInVerdict(after.address)}`;
  report.expect(after.address === before.address && after.text === before.text, `${what}${elsewhere}`);
}

/**
 * Whether the token the server printed is in the entry shown: its address or state, the title or the text.
 * @param {import("../lib/visit.mjs").Visit} visit
 */
async function holdsToken(visit) {
  const token = JSON.stringify(new URL(visit.address).hash.replace(/^#token=/, ""));
  const holding = await visit.page.evaluate(
    `[location.href,JSON.stringify(history.state),document.title,document.body.innerText].filter(t=>(t??'').includes(${token})).length`,
  );
  return holding > 0;
}

/**
 * Each history entry the walk comes to is read as it is shown, so the entries between the ends are read too.
 * @param {import("../lib/visit.mjs").Visit} visit
 * @param {string[]} holdingToken
 * @param {string} where
 */
async function noteIfHoldingToken(visit, holdingToken, where) {
  if (await holdsToken(visit)) holdingToken.push(where);
}

/**
 * The token is in the address the server printed and, once the app has read it, in no entry the walk came to.
 * @param {import("../lib/visit.mjs").Visit} visit @param {string[]} holdingToken where the walk found it
 */
function expectNoToken({ report }, holdingToken) {
  const found = holdingToken.length > 0 ? `; found: ${holdingToken.join(", ")}` : "";
  report.expect(holdingToken.length === 0, `the token is in no address, history entry, title or text${found}`);
}
