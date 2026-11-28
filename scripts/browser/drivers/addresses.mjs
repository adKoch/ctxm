// Every screen of the tour keeps its address and what it shows through a reload, then through back and forward over
// the whole tour; the server's token is never part of an address, a history entry or the page's text
// (.claude/rules/web-ui.md rules 3 and 7; wiki/pages/web-ui/screens/addresses/README.md). The hostile project's name
// shows escaped before and after its reload.

import { openApp, openScreen, shownScreen } from "../lib/screens.mjs";
import { expectShownEscaped } from "./steps/hostile.mjs";
import { HOSTILE_SCREEN, TOUR_FIXTURES, tourOf } from "./steps/tour.mjs";

export const addresses = { name: "addresses", inDefaultRun: true, fixtures: TOUR_FIXTURES, drive };

/** @param {import("../lib/visit.mjs").Visit} visit */
async function drive(visit) {
  await openApp(visit.page, visit.address);
  const tour = tourOf(visit.root);
  const shown = [];
  for (const screen of tour) {
    shown.push(await expectKeptByReload(visit, screen));
  }
  await expectKeptByBackAndForward(visit, tour, shown);
  await expectNoToken(visit);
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

async function expectHostileEscaped(visit, screen, when) {
  if (screen.name === HOSTILE_SCREEN) await expectShownEscaped(visit, `the ${screen.name} ${when}`);
}

/** The tour left one history entry per screen, in its order: back walks them to the first, forward to the last. */
async function expectKeptByBackAndForward(visit, tour, shown) {
  for (let index = tour.length - 2; index >= 0; index -= 1) {
    await visit.page.back();
    await expectShownAt(visit, "back", { screen: tour[index], text: shown[index] });
  }
  for (let index = 1; index < tour.length; index += 1) {
    await visit.page.forward();
    await expectShownAt(visit, "forward", { screen: tour[index], text: shown[index] });
  }
}

async function expectShownAt(visit, way, { screen, text }) {
  const before = { address: screen.address, text };
  const after = await shownScreen(visit.page);
  expectSame(visit, { before, after }, `${way} comes to the ${screen.name} at its address, showing what it showed`);
}

/** The verdict names the address the tab came to when it is not the one expected, unless it holds the token. */
function expectSame({ report }, { before, after }, what) {
  const shown = after.address.includes("token") ? "an address holding the token" : after.address;
  const elsewhere = after.address === before.address ? "" : `; came to ${shown}`;
  report.expect(after.address === before.address && after.text === before.text, `${what}${elsewhere}`);
}

/** The token is in the address the server printed, and nowhere the page keeps or shows once the app has read it. */
async function expectNoToken(visit) {
  const token = JSON.stringify(new URL(visit.address).hash.replace(/^#token=/, ""));
  const holding = await visit.page.evaluate(
    `[location.href,JSON.stringify(history.state),document.title,document.body.innerText].filter(t=>(t??'').includes(${token})).length`,
  );
  visit.report.expect(holding === 0, "after the tour the token is in no address, history entry, title or text");
}
