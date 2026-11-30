// Every screen of the tour from the keyboard: Tab reaches its controls and each one shows its focus; on the Library
// Tab reaches the sidebar's sections, and Enter on a link follows it (.claude/rules/web-ui.md rule 11). The control
// comes first, so a focus check that went blind fails the run.

import { rememberUnfocusedLooks, tabStops, tabTo } from "../lib/focus.mjs";
import { press } from "../lib/input.mjs";
import { openApp, openScreen } from "../lib/screens.mjs";
import { expectTheFocusControl } from "./steps/controls.mjs";
import { expectNoCspViolation } from "./steps/csp.mjs";
import { expectShownEscaped } from "./steps/hostile.mjs";
import { expectWholeTourRead, HOSTILE_SCREEN, TOUR_FIXTURES, tourOf } from "./steps/tour.mjs";

export const keyboard = { name: "keyboard", inDefaultRun: true, fixtures: TOUR_FIXTURES, drive };

/** Enough for the controls of the busiest screen of the tour and the way round. */
const MOST_STOPS = 40;
const SECTIONS = ["Library", "Projects", "Compose"];
const FOLLOWED = { screen: "not-found screen", link: "Go to the Library", address: "#/library" };
const BLUR = "document.activeElement?.blur()";

/** @param {import("../lib/visit.mjs").Visit} visit */
async function drive(visit) {
  await openApp(visit.page, visit.address);
  await expectTheFocusControl(visit);
  const tour = tourOf(visit.root);
  let read = 0;
  for (const screen of tour) {
    await expectEachStopShowsFocus(visit, screen);
    read += 1;
  }
  expectWholeTourRead(visit.report, read, tour);
  await expectEnterFollows(visit, /** @type {import("../lib/screens.mjs").Screen} */ (find(tour, FOLLOWED.screen)));
  await expectNoCspViolation(visit);
}

/** @param {import("../lib/screens.mjs").Screen[]} tour @param {string} name */
function find(tour, name) {
  return tour.find((screen) => screen.name === name);
}

/** @param {import("../lib/visit.mjs").Visit} visit @param {import("../lib/screens.mjs").Screen} screen */
async function expectEachStopShowsFocus(visit, screen) {
  await openScreen(visit.page, screen);
  if (screen.name === HOSTILE_SCREEN) await expectShownEscaped(visit, `the ${screen.name}`);
  await visit.page.evaluate(BLUR);
  await rememberUnfocusedLooks(visit.page);
  const { stops, closed } = await tabStops(visit.page, MOST_STOPS);
  visit.report.log(`TAB STOPS of the ${screen.name}: ${stops.map(({ control }) => control).join(", ")}`);
  const hidden = stops.filter(({ shown }) => !shown).map(({ control }) => control);
  const named = hidden.length > 0 ? `; not shown: ${hidden.join(", ")}` : "";
  visit.report.expect(
    stops.length > 0 && hidden.length === 0,
    `each of the ${stops.length} Tab stops of the ${screen.name} shows its focus${named}`,
  );
  visit.report.expect(closed, `Tab comes round to the first stop of the ${screen.name}, so no stop is left unchecked`);
  if (screen.name === "library") expectSectionsReached(visit, stops);
}

/** @param {import("../lib/visit.mjs").Visit} visit @param {import("../lib/focus.mjs").FocusedControl[]} stops */
function expectSectionsReached({ report }, stops) {
  const reached = SECTIONS.filter((section) => stops.some(({ control }) => control === `A "${section}"`));
  report.expect(
    reached.length === SECTIONS.length,
    `Tab reaches the sidebar's ${SECTIONS.join(", ")} (${reached.join(", ")})`,
  );
}

/** @param {import("../lib/visit.mjs").Visit} visit @param {import("../lib/screens.mjs").Screen} screen */
async function expectEnterFollows(visit, screen) {
  await openScreen(visit.page, screen);
  await visit.page.evaluate(BLUR);
  const reached = await tabTo(visit.page, FOLLOWED.link, MOST_STOPS);
  await press(visit.page, "Enter");
  const followed = await visit.page.becomes(`location.hash===${JSON.stringify(FOLLOWED.address)}`);
  visit.report.expect(
    reached && followed,
    `Enter on "${FOLLOWED.link}" of the ${screen.name} opens ${FOLLOWED.address}`,
  );
}
