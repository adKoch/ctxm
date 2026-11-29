// A template's versions (REQ-010 §2.7; .claude/rules/web-ui.md rules 7 and 11): ArrowDown on the version selector
// opens each release at its own address and the selector keeps the focus; a reload, back and forward come to the
// version with the selector and the page showing it; "Show the latest" pressed from the keyboard puts the focus on
// the new selector; after Stay on the leave question the selector shows the version the page still shows. On the
// hostile template, whose target's NBSP shows escaped on every version.

import { conflictedProjects } from "../fixtures/conflicts.mjs";
import { hostileProject } from "../fixtures/hostile.mjs";
import { emptyLibrary } from "../fixtures/root.mjs";
import { tabTo } from "../lib/focus.mjs";
import { focus, insertText, press } from "../lib/input.mjs";
import { addressInVerdict, openApp, openScreen, SCREEN_TEXT, shownScreen } from "../lib/screens.mjs";
import { expectNoCspViolation, expectNothingReported } from "./steps/csp.mjs";

export const templateVersions = {
  name: "template-versions",
  inDefaultRun: true,
  fixtures: [emptyLibrary, conflictedProjects, hostileProject],
  drive,
};

const LATEST = { name: "hostile template", address: "#/template/hostile", heading: "Template hostile" };
/** The fixture releases `hostile` at 1.0, then 1.1: the selector lists 1.1 first. */
const RELEASES = ["1.1", "1.0"];
/** The template's target as the page must show it, and as it must never show; written here, not derived, so a
 * fixture that planted nothing fails. The library refuses RLO and ZWSP in a target, so NBSP is its one. */
const SHOWN_TARGET = String.raw`ev\u{a0}il.txt`;
const RAW_TARGET = "ev il.txt";
const READ_ONLY = "Released version, read-only";
const SHOW_LATEST = "Show the latest";
const TYPED = "typed by the driver";
/** Enough for the controls of a template page and the way round. */
const MOST_STOPS = 40;
/** The field labelled Version, found by its label's words as a user finds it. */
const FIELD = `[...document.querySelectorAll('main label')].find(l=>l.querySelector('span')?.textContent==='Version')?.querySelector('select')`;
const SHOWN = `(()=>{const f=${FIELD};return {address:location.hash,chosen:f?.selectedOptions[0]?.textContent??'(no selector)',said:[...document.querySelectorAll('main [role=status]')].map(s=>s.innerText).join(' '),text:${SCREEN_TEXT}}})()`;
/** The selector has the focus and is shown: a key then acts on a control the user sees. */
const FOCUSED = `(()=>{const f=${FIELD};return !!f&&document.activeElement===f&&f.getBoundingClientRect().width>0})()`;
const ASKED = "!!document.querySelector('dialog[open]')";
const EDITOR_TEXT = "document.querySelector('main .cm-content')?.innerText??''";
const BLUR = "document.activeElement?.blur()";

/** @param {string} version @returns {string} the address of the template at a release */
const at = (version) => `${LATEST.address}/version/${version}`;

/** @param {import("../lib/visit.mjs").Visit} visit */
async function drive(visit) {
  await openApp(visit.page, visit.address);
  await openScreen(visit.page, LATEST);
  await expectAt(visit, "the template's address", { address: LATEST.address, chosen: "Latest" });
  await visit.page.evaluate(`(${FIELD}).focus()`);
  for (const version of RELEASES) {
    await expectArrowDownOpens(visit, version);
  }
  await expectNoCspViolation(visit);
  await expectKeptThroughHistory(visit);
  await expectShowTheLatestFocusesTheSelector(visit);
  await expectStayKeepsTheLatest(visit);
  await expectNoCspViolation(visit);
  expectNothingReported(visit);
}

/**
 * ArrowDown on the focused selector, as a keyboard user changes it, never a focus given again before the key.
 * @param {import("../lib/visit.mjs").Visit} visit @param {string} version the one below the chosen
 */
async function expectArrowDownOpens(visit, version) {
  await press(visit.page, "ArrowDown");
  await expectAt(visit, `ArrowDown on the selector`, { address: at(version), chosen: version });
  visit.report.expect(await visit.page.becomes(FOCUSED), `the selector keeps the focus after opening ${version}`);
}

/**
 * From 1.0: a reload, back to 1.1, back to the latest, forward to 1.1.
 * @param {import("../lib/visit.mjs").Visit} visit
 */
async function expectKeptThroughHistory(visit) {
  await visit.page.reload();
  await expectAt(visit, "a reload", { address: at("1.0"), chosen: "1.0" });
  await visit.page.back();
  await expectAt(visit, "back", { address: at("1.1"), chosen: "1.1" });
  await visit.page.back();
  await expectAt(visit, "back again", { address: LATEST.address, chosen: "Latest" });
  await visit.page.forward();
  await expectAt(visit, "forward", { address: at("1.1"), chosen: "1.1" });
}

/**
 * On a released version, Tab to "Show the latest" and Enter: the button goes with its screen, so the new selector
 * must have the focus.
 * @param {import("../lib/visit.mjs").Visit} visit
 */
async function expectShowTheLatestFocusesTheSelector(visit) {
  await visit.page.evaluate(BLUR);
  const reached = await tabTo(visit.page, SHOW_LATEST, MOST_STOPS);
  visit.report.expect(reached, `Tab reaches "${SHOW_LATEST}" on a released version`);
  await press(visit.page, "Enter");
  await expectAt(visit, `Enter on "${SHOW_LATEST}"`, { address: LATEST.address, chosen: "Latest" });
  visit.report.expect(await visit.page.becomes(FOCUSED), `the shown selector has the focus after "${SHOW_LATEST}"`);
}

/**
 * Once the screen has settled: the address, the selector's chosen words and the page's own words agree, and the
 * hostile target shows escaped. An address that holds the token is not named (`addressInVerdict`).
 * @param {import("../lib/visit.mjs").Visit} visit @param {string} how
 * @param {{ address: string, chosen: string }} expected
 */
async function expectAt({ page, report }, how, { address, chosen }) {
  await page.becomes(`location.hash===${JSON.stringify(address)}`);
  await shownScreen(page);
  const shown = await page.evaluate(SHOWN);
  const pageSays = chosen === "Latest" ? !shown.said.includes(READ_ONLY) : shown.said.includes(`Version ${chosen}`);
  report.expect(
    shown.address === address && shown.chosen === chosen && pageSays,
    `${how} comes to ${address}, the selector and the page on ${chosen}; came to ${addressInVerdict(shown.address)}, the selector on ${shown.chosen}`,
  );
  report.expect(
    shown.text.includes(SHOWN_TARGET) && !shown.text.includes(RAW_TARGET),
    `${how}: the template's target shows its NBSP escaped (${SHOWN_TARGET}), never raw`,
  );
}

/**
 * An edited description, a version chosen from the keyboard, then Stay: the page stays on the latest with the edit,
 * and so must the selector.
 * @param {import("../lib/visit.mjs").Visit} visit
 */
async function expectStayKeepsTheLatest(visit) {
  const { page, report } = visit;
  await openScreen(page, LATEST);
  await page.click("Edit");
  await focus(page, "main .cm-content");
  await insertText(page, TYPED);
  await page.evaluate(`(${FIELD}).focus()`);
  await press(page, "ArrowDown");
  report.expect(await page.becomes(ASKED), "choosing a version with the description edited asks before leaving");
  await page.click("Stay", "document.querySelector('dialog[open]')");
  await page.becomes(`!${ASKED}`);
  const shown = await page.evaluate(SHOWN);
  report.expect(
    shown.address === LATEST.address && shown.chosen === "Latest",
    `after Stay the address and the selector show the latest; the selector shows ${shown.chosen} at ${addressInVerdict(shown.address)}`,
  );
  report.expect((await page.evaluate(EDITOR_TEXT)).includes(TYPED), "after Stay the edit is kept");
}
